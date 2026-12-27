//! BD-0082.3. Synthetic evaluator fixtures, never an oracle freeze.
use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
    money::Currency,
    time::{CivilDate, Tick},
};
use frr_gen::{
    LinkKind,
    card::FxPathCard,
    generated::{GeneratedWorld, ShortlineCards, generate_world, mini::ID},
    world::{Evaluator, Intake, MINI_ADDRESSES, MiniPanel, RequestKey, Role, WorldError},
};
use std::collections::BTreeSet;

const PARENT: &str = "gen:shortline/v1";
const DAY: i64 = 86_400_000;

fn principal() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(1),
        kind: PrincipalKind::Human,
        registry_head: Digest::hash(b"mini scenario scorer"),
    }
}

fn fixture() -> (Evaluator, GeneratedWorld) {
    let mut store = Evaluator::default();
    let world = generate_world(&mut store, ID, 42).unwrap();
    (store, world)
}

fn discovery() -> Evaluator {
    let mut store = Evaluator::default();
    store.seal_shortline(7, [23; 32]).unwrap();
    store
}

fn pool(store: &mut Evaluator, index: u64) -> Result<MiniPanel, WorldError> {
    MiniPanel::seal(
        store,
        RequestKey {
            campaign: Digest::hash(b"fixture"),
            selection_family: Digest::hash(b"test track"),
            index,
        },
        Digest::hash(b"fixture evaluator"),
        [47; 32],
    )
}

fn intake() -> Intake {
    Intake {
        task: Digest::hash(b"seven days"),
        rule: Digest::hash(b"frozen menus"),
        strata: vec![Digest::hash(b"synthetic")],
        budget: 32,
        clusters: 32,
        candidate: Digest::hash(b"fixture candidate"),
        baseline: Digest::hash(b"fixture baseline"),
    }
}

#[test]
fn mini_counts() {
    let (store, world) = fixture();
    let key = store
        .open(&store.grant(principal(), Role::Scorer), &world.sealed)
        .unwrap();
    let t = key.generated.unwrap();
    let links = &t.network.links;
    let spine: u64 = links
        .iter()
        .filter(|l| l.kind == LinkKind::Main)
        .map(|l| l.length.get())
        .sum();
    assert_eq!(spine, 16 * 1_609_344);
    assert!(spine <= 20 * 1_609_344);
    assert_eq!(t.network.customers.len(), 3);
    assert_eq!(
        t.sites
            .iter()
            .filter(|s| s.value.role == "customer")
            .count(),
        3
    );
    for anchor in &t.network.customers {
        let spurs = links
            .iter()
            .filter(|l| l.kind == LinkKind::CustomerSpur && (l.from == *anchor || l.to == *anchor))
            .collect::<Vec<_>>();
        assert_eq!(spurs.len(), 1);
        assert!(spurs[0].spur_approach.is_some() && spurs[0].length.get() >= 18_000);
    }
    assert_eq!(key.rights.interchanges.len(), 1);
    assert_eq!(
        t.firms
            .iter()
            .filter(|r| r.value.kind == "scripted partner")
            .count(),
        1
    );
    assert_eq!(t.vehicles.len(), 32);
    assert_eq!(t.vehicles.iter().filter(|v| v.value.locomotive).count(), 2);
    assert_eq!(t.employees.len(), 4);
    assert_eq!(t.schedules.len(), 7);
    for (day, job) in t.schedules.iter().enumerate() {
        let start = day as i64 * DAY;
        let stops = t
            .services
            .iter()
            .filter(|s| s.value.train == job.key)
            .collect::<Vec<_>>();
        assert_eq!(stops.len(), 5);
        assert!(start <= job.value.ready.get() && job.value.ready == stops[0].value.window.start);
        assert!(stops[4].value.window.end.get() <= start + DAY);
        assert_eq!(stops[0].value.origin, stops[4].value.destination);
    }
    eprintln!(
        "checked 16-mile spine, three declared spurs, scripted partner, 2 engines, 30 cars and 7 returning jobs"
    );
}

#[test]
fn mini_rfq_schedule() {
    let mut store = discovery();
    let mut panel = pool(&mut store, 1).unwrap();
    panel.accept(intake()).unwrap();
    let scorer = store.grant(principal(), Role::Scorer);
    let worlds = panel.roster().unwrap();
    assert_eq!(worlds.len(), 32);
    for world in worlds {
        let key = store.open(&scorer, &world.sealed).unwrap();
        let t = key.generated.unwrap();
        assert_eq!(t.mini_card().unwrap().rfq_days, [1, 4]);
        assert_eq!(t.orders.len(), 6);
        assert_eq!(
            t.orders
                .iter()
                .map(|o| o.value.car)
                .collect::<BTreeSet<_>>()
                .len(),
            6
        );
        assert!(
            t.released_orders(Tick::new(3 * DAY - 1), [None, Some(1)])
                .is_err()
        );
        assert!(t.released_orders(Tick::ZERO, [Some(0), None]).is_err());
        assert_eq!(
            t.released_orders(Tick::ZERO, [Some(1), None])
                .unwrap()
                .len(),
            3
        );
        for left in [None, Some(1), Some(160_000), Some(u32::MAX)] {
            for right in [None, Some(1), Some(160_000), Some(u32::MAX)] {
                let rows = t
                    .released_orders(Tick::new(3 * DAY), [left, right])
                    .unwrap();
                let mut count = 0;
                for r in &t.private_reserve_minor {
                    for (quote, due) in [(left, DAY), (right, 4 * DAY)] {
                        let fits = quote.is_some_and(|q| q <= r.value);
                        let matches = rows
                            .iter()
                            .filter(|o| o.value.destination == r.key && o.value.due.get() == due)
                            .count();
                        assert_eq!(matches, usize::from(fits));
                        count += matches;
                    }
                }
                assert_eq!(rows.len(), count);
                assert!(count <= 6);
            }
        }
        for r in &t.private_reserve_minor {
            let at = t
                .released_orders(Tick::ZERO, [Some(r.value), None])
                .unwrap();
            let over = t
                .released_orders(Tick::ZERO, [Some(r.value + 1), None])
                .unwrap();
            assert!(at.iter().any(|o| o.value.destination == r.key));
            assert!(!over.iter().any(|o| o.value.destination == r.key));
        }
    }
    eprintln!(
        "32 sealed worlds, two RFQ dates, 16 paired decisions each and all customer reserve boundaries"
    );
}

#[test]
fn mini_yard_same_digest() {
    let (mut store, world) = fixture();
    let full = generate_world(&mut store, PARENT, 42).unwrap();
    let scorer = store.grant(principal(), Role::Scorer);
    let key = store.open(&scorer, &world.sealed).unwrap();
    let parent = store.open(&scorer, &full.sealed).unwrap();
    let setup = parent
        .generated
        .unwrap()
        .shortline_setup(parent.operating)
        .unwrap();
    let t = key.generated.unwrap();
    let yard = Digest::hash(include_bytes!("../../../fixtures/yard/fx-flat-1.toml"));
    assert_eq!(setup.yard().digest, yard);
    assert_eq!(t.yard, yard);
    assert_eq!(t.mini_card().unwrap().yard_digest, yard);
    let idle = t.mini_spares(key.operating).unwrap();
    let spec = setup
        .yard()
        .spec
        .receiving
        .iter()
        .find(|track| track.id == idle.value.track)
        .unwrap();
    assert_eq!(idle.value.clear_mm, spec.clear_mm);
    assert_eq!(idle.value.unit, spec.unit);
    assert!(t.mini_spares(parent.operating).is_err());
    eprintln!(
        "both yard bindings verified against fixture bytes, spare cut joined, foreign operating root rejected"
    );
}

#[test]
fn mini_hazard_inherited() {
    let mut store = discovery();
    let world = generate_world(&mut store, ID, 42).unwrap();
    let full = generate_world(&mut store, PARENT, 42).unwrap();
    let grant = store.grant(principal(), Role::Scorer);
    let key = store.open(&grant, &world.sealed).unwrap();
    let parent = store.open(&grant, &full.sealed).unwrap();
    let private = parent.hazard.unwrap().compiled_commitment().unwrap();
    assert!(key.hazard.unwrap().compiled_commitment().unwrap() == private);
    let paired = store
        .mini_comparison(&grant, &world.sealed, &full.sealed)
        .unwrap();
    assert_eq!(paired.window.start, Tick::ZERO);
    assert_eq!(paired.window.end, Tick::new(7 * DAY));
    assert!(paired.hazard_digest == paired.shortline_hazard_digest);
    assert!(paired.hazard_digest != private.digest());
    assert!(!key.generated.unwrap().mini_card().unwrap().hazmat);
    assert!(paired.loaded_car_mm > 0);
    assert_eq!(paired.hazmat_car_mm, 0);
    assert!(
        store
            .mini_comparison(
                &store.grant(principal(), Role::Reader),
                &world.sealed,
                &full.sealed
            )
            .is_err()
    );
    assert!(
        store
            .mini_comparison(&grant, &full.sealed, &world.sealed)
            .is_err()
    );
    store.seal_shortline(8, [67; 32]).unwrap();
    let changed = generate_world(&mut store, PARENT, 42).unwrap();
    assert!(
        store
            .mini_comparison(&grant, &world.sealed, &changed.sealed)
            .is_err()
    );
    eprintln!(
        "law inherited, seven-day nonzero loaded exposure, no hazmat car-miles, foreign law refused"
    );
}

fn root(domain: &str, value: impl serde::Serialize) -> Digest {
    Digest::hash(&serde_json::to_vec(&(domain, value)).unwrap())
}

#[test]
fn mini_complete_rosters_frozen() {
    let (store, world) = fixture();
    let key = store
        .open(&store.grant(principal(), Role::Scorer), &world.sealed)
        .unwrap();
    let t = key.generated.unwrap();
    let spec = t.mini_card().unwrap();
    let board = &t.boards[0].value;
    let [e1, e2, c1, c2] = board[..] else {
        panic!("four turns required")
    };
    let calls = (0..7)
        .map(|day| spec.pairs(board, day).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(calls[0], [[e1, c1], [e2, c1]]);
    assert_eq!(t.schedules[0].value.crew, e1);
    assert!(spec.pairs(&[e1, e1, c1, c2], 0).is_err());
    assert!(spec.pairs(board, 7).is_err());
    let mut prior = std::collections::BTreeMap::new();
    for (i, pairs) in calls.iter().enumerate() {
        let job = &t.schedules[i].value;
        let mut choices = Vec::new();
        for (engineer, conductor) in [(e1, c1), (e1, c2), (e2, c1), (e2, c2)] {
            let pair = [engineer, conductor];
            if pair.contains(&board[usize::from(spec.off_turn[i])]) {
                continue;
            }
            for id in pair {
                let employee = t.employees.iter().find(|e| e.key == id).unwrap();
                assert_eq!(employee.value.board, t.boards[0].key);
                assert!(employee.value.available_at.get() <= job.ready.get() - spec.call_lead_ms);
            }
            choices.push(pair);
        }
        assert_eq!(choices.as_slice(), pairs);
        let first = choices
            .iter()
            .min_by_key(|p| p.map(|id| prior.get(&id).copied()))
            .unwrap();
        assert_eq!(job.crew, first[0]);
        for id in first {
            prior.insert(*id, i);
        }
    }
    let base = root("frr.gen.boards/v1", (1u16, &t.boards));
    let digest = |calls: &[[[frr_core::key::EntityKey; 2]; 2]]| {
        root(
            "frr.gen.boards/complete-pairs/v1",
            (base, spec.call_lead_ms, calls),
        )
    };
    assert_eq!(digest(&calls), key.crews.boards);
    let mut altered = calls;
    altered[3].swap(0, 1);
    assert_ne!(digest(&altered), key.crews.boards);
    eprintln!(
        "both roles, declared relief, first-out reference and all seven crew menus in CrewScenario"
    );
}

#[test]
fn mini_32_addresses_committed() {
    assert!(pool(&mut Evaluator::default(), 1).is_err());
    let mut store = discovery();
    let mut panel = pool(&mut store, 1).unwrap();
    assert!(panel.intake().is_none() && panel.roster().is_none());
    let before = panel.address_commitment();
    let card = panel.world_card_digest();
    let mut short = intake();
    short.clusters -= 1;
    assert!(panel.accept(short).is_err());
    let mut cheap = intake();
    cheap.budget -= 1;
    assert_eq!(panel.accept(cheap), Err(WorldError::BudgetExhausted));
    assert!(panel.roster().is_none());
    let roster = panel.accept(intake()).unwrap();
    assert_eq!(panel.intake().unwrap().1, roster);
    assert_eq!(panel.address_commitment(), before);
    assert!(panel.accept(intake()).is_err());
    let members = |p: &MiniPanel| {
        p.roster()
            .unwrap()
            .iter()
            .map(|w| {
                assert_eq!(w.report.world_card_digest, card);
                w.sealed.commitment()
            })
            .collect::<BTreeSet<_>>()
    };
    let worlds = members(&panel);
    assert_eq!(worlds.len(), MINI_ADDRESSES as usize);
    assert!(worlds.len() >= 32);
    let mut again = pool(&mut store, 1).unwrap();
    assert_eq!(panel.campaign_commitment(), again.campaign_commitment());
    assert_eq!(again.address_commitment(), before);
    let mut revised = intake();
    revised.candidate = Digest::hash(b"other comparator");
    assert_ne!(again.accept(revised).unwrap(), roster);
    assert_eq!(members(&again), worlds);
    let next = pool(&mut store, 2).unwrap();
    assert_ne!(next.address_commitment(), before);
    eprintln!(
        "synthetic test only, 32 unique members precede intake, candidate-independent pool, card={card}, pool={before}"
    );
}

#[test]
fn mini_tables_use_bd0328_schemas() {
    let (store, world) = fixture();
    let key = store
        .open(&store.grant(principal(), Role::Scorer), &world.sealed)
        .unwrap();
    let t = key.generated.unwrap();
    let r = &world.report;
    assert_eq!(r.schema_version, 1);
    assert_eq!(r.table_digests.len(), 19);
    // The same nine realization fields go into the writer for every layout.
    let source = syn::parse_file(include_str!("../src/world.rs")).unwrap();
    let fields = source
        .items
        .into_iter()
        .find_map(|item| match item {
            syn::Item::Struct(s) if s.ident == "Realization" => Some(s.fields),
            _ => None,
        })
        .unwrap();
    let schemas = fields
        .iter()
        .map(|f| {
            let syn::Type::Path(ty) = &f.ty else {
                panic!("unnamed schema")
            };
            ty.path.segments.last().unwrap().ident.to_string()
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(fields.len(), 9);
    assert_eq!(
        schemas,
        BTreeSet::from(
            [
                "NetworkRealization",
                "OperatingSetup",
                "ShipperPopulation",
                "TrafficScenario",
                "CrewScenario",
                "AssetAndConditionState",
                "InitialCashState",
                "SealedFirmTypes",
                "RightsRealization"
            ]
            .map(String::from)
        )
    );
    assert_eq!(key.topology.graph, r.table_digests["graph"]);
    assert_eq!(key.operating.resources, r.table_digests["resources"]);
    assert_eq!(key.shippers.sites, r.table_digests["sites"]);
    assert_eq!(key.traffic.orders, r.table_digests["orders"]);
    assert_eq!(key.crews.boards, r.table_digests["boards"]);
    assert_eq!(key.assets.assets, r.table_digests["assets"]);
    assert_eq!(key.firm_types, r.table_digests["firm_types"]);
    assert_eq!(key.initial_cash.opening_cash.len(), 2);
    assert_eq!(key.rights.interchanges.len(), 1);
    assert!(t.mini_card().is_ok());
    assert!(t.shortline_setup(key.operating).is_err() && t.hump_setup(key.operating).is_err());
    assert_eq!(t.network.card, ID);
    let frr_gen::world::TopologySpec::Generated {
        grammar,
        parameters,
    } = frr_gen::world::TopologySpec::shortline(ID).unwrap()
    else {
        panic!("missing generated parameters")
    };
    assert_eq!(r.lineage.parameters, parameters.digest());
    assert_eq!(r.lineage.grammar, grammar.digest());
    eprintln!("nine v1 realization schemas, generated grammar and 19 committed component roots");
}

#[test]
fn mini_fx_card_empty_series() {
    let (store, world) = fixture();
    let key = store
        .open(&store.grant(principal(), Role::Scorer), &world.sealed)
        .unwrap();
    let t = key.generated.unwrap();
    let card = t.mini_card().unwrap();
    let fx: &FxPathCard = &card.fx;
    assert!(fx.series.is_empty());
    assert_eq!(card.currency, Currency::Usd);
    assert!(
        key.initial_cash
            .opening_cash
            .iter()
            .all(|(_, c)| c.currency() == Currency::Usd)
    );
    assert_eq!(&t.fx, fx);
    let r = &world.report;
    let day = key.operating.epoch.origin().get().div_euclid(DAY);
    let actual = fx
        .validate(CivilDate::from_unix_day(day).unwrap(), 7, &[])
        .unwrap();
    assert_eq!(actual, r.fx_path_digest);
    // Re-encode the addresses independently. A committed path must not
    // disappear even when it contains no rates.
    let registry: toml::Value =
        toml::from_str(include_str!("../../../registries/generated_topology.toml")).unwrap();
    let base = root(
        "frr.gen.card-set/v1",
        (
            &registry["rules"],
            r.lineage.parameters,
            &registry["profile"],
            r.yard_digest,
            &registry["exclusions"]["digest"],
            r.resampling_rule,
        ),
    );
    let scenario = root(
        "frr.gen.shortline-mini/v1",
        (base, card, ShortlineCards::load().unwrap().digest()),
    );
    assert_eq!(
        root("frr.gen.world-cards/v1", (scenario, actual)),
        r.world_card_digest
    );
    assert_ne!(
        root("frr.gen.world-cards/v1", scenario),
        r.world_card_digest
    );
    eprintln!(
        "USD balances, parent FxPathCard and empty seven-day FX path bound to world card {}",
        r.world_card_digest
    );
}

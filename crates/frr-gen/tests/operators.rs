//! BD-0065.3. Every answer goes through a registered operator, the sealed
//! Shortline evaluator, an actual committed prefix and the release scheduler.
include!("support/disclosure_world.rs");
use frr_core::{
    ids::AccessClass,
    lane::{SealedRunNamespace, Taint},
};
use frr_gen::disclosure::{operators::*, *};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::{cell::Cell, collections::BTreeSet};

include!("operators/filings.rs");
include!("operators/crossings.rs");
include!("operators/geography.rs");

const CUT: i64 = 80_000_100;

fn fixture(s: Series) -> &'static str {
    match s {
        Series::Puws => include_str!("../cards/operators/puws.json"),
        Series::Road => include_str!("../cards/operators/road.json"),
        Series::Tonnage => include_str!("../cards/operators/tonnage.json"),
        Series::Service => include_str!("../cards/operators/service.json"),
        Series::TrainMiles => include_str!("../cards/operators/train_miles.json"),
        Series::Tariffs => include_str!("../cards/operators/tariffs.json"),
        Series::Crossings => include_str!("../cards/operators/crossings.json"),
        Series::Incidents => include_str!("../cards/operators/incidents.json"),
        Series::Emissions => include_str!("../cards/operators/emissions.json"),
        Series::Terrain => include_str!("../cards/operators/terrain.json"),
        Series::Mapping => include_str!("../cards/operators/mapping.json"),
        Series::StateGis => include_str!("../cards/operators/state_gis.json"),
        Series::Anchors => include_str!("../cards/operators/anchors.json"),
    }
}

fn sample(s: Series) -> Value {
    serde_json::from_str(fixture(s)).expect("hand-computed example")
}

fn facts(s: Series) -> Vec<Value> {
    sample(s)["facts"].as_array().unwrap().clone()
}

fn window(cut: i64) -> ReportWindow {
    ReportWindow {
        start_ms: 0,
        end_ms: 80_000_000,
        release_cut_ms: cut,
    }
}

fn bind(s: Series, cuts: &[i64]) -> Forward {
    let Role::Actor { desk, .. } = actor() else {
        panic!("Shortline actor")
    };
    let schedule = Schedule {
        regime: RegimeVersionId::from_digest(d(7)),
        scope: d(s as u8 + 41),
        audience: AccessClass::Actor(person(1).id),
        releases: cuts
            .iter()
            .map(|&cut| Release {
                window: window(cut),
                published_ms: cut + 1,
                delivered_ms: cut + 2,
                recipient: Audience::Actor {
                    principal: person(1),
                    desk,
                },
            })
            .collect(),
        reads: Taint::default(),
    };
    Forward::bind(s, schedule).expect("registered analogue")
}

fn setup(mirror: &DisclosureMirror) -> (Evaluator, SealedWorld) {
    let mut owner = Evaluator::default();
    let mut family = Mini::new(hazard(None));
    family.spec.disclosure = mirror.id();
    let context = DrawContext {
        records: vec![],
        reports: mirror.report_processes(),
    };
    let sealed = family.draw_at(&mut owner, &context);
    let streams = family.streams();
    for n in context.reports {
        streams.draws(Process::Report(n)).expect("report stream");
    }
    (owner, sealed)
}

// This clock only makes the budget path deterministic. It is never used as
// an episode measurement. Actual thread time lives at the composition root.
#[derive(Default)]
struct StepClock(Cell<u64>);
impl CoreMeter for StepClock {
    fn core_ns(&self) -> u64 {
        self.0.set(self.0.get() + 1);
        self.0.get()
    }
}

fn episode(purpose: Purpose) -> EpisodeSpec {
    EpisodeSpec {
        arm: d(31),
        namespace: SealedRunNamespace(d(32)),
        purpose,
        mirror_budget_ns: 1_000_000,
    }
}

fn delta(card: &OperatorCard, n: usize, row: &Value) -> FactDelta {
    let mut key = [0; 32];
    key[0..2].copy_from_slice(&card.process.to_be_bytes());
    key[24..].copy_from_slice(&(n as u64).to_be_bytes());
    FactDelta {
        schema: card.input_schema.clone(),
        scope: card.scope,
        key: Digest::from_bytes(key),
        observed_ms: 3,
        change: Change::Insert(Contribution::Row(serde_json::to_vec(row).unwrap())),
        reads: Taint::default(),
    }
}

fn frame(card: &OperatorCard, values: &[Value]) -> Vec<FactDelta> {
    values
        .iter()
        .enumerate()
        .map(|(i, v)| delta(card, i, v))
        .collect()
}

fn once(s: Series, purpose: Purpose, values: &[Value]) -> Result<RenderedBatch, RenderError> {
    let op = bind(s, &[CUT]);
    let id = op.contract().operator;
    let events = frame(op.card(), values);
    let mirror = Forward::register(vec![op])?;
    let (owner, sealed) = setup(&mirror);
    let clock = StepClock::default();
    let mut e = mirror.begin(&owner, &sealed, episode(purpose), &clock)?;
    let prefix = e.commit(e.prefix(), CUT, &events)?;
    e.render(id, window(CUT), prefix)
}
fn rows(batch: &RenderedBatch) -> Vec<Value> {
    batch
        .rows()
        .iter()
        .map(|r| {
            assert_eq!(r.last(), Some(&b'\n'));
            serde_json::from_slice(r).expect("complete ordinary report row")
        })
        .collect()
}
fn render(s: Series, values: &[Value]) -> Vec<Value> {
    let batch = once(s, Purpose::Discovery, values).unwrap_or_else(|e| panic!("{s:?}: {e:?}"));
    batch.validate().unwrap();
    assert_eq!(batch.manifest().purpose, Purpose::Discovery);
    assert!(!batch.manifest().unverified.is_empty());
    rows(&batch)
}
fn known(s: Series) -> Vec<Value> {
    let f = sample(s);
    let expected = f["expected"].as_array().unwrap();
    let result = render(s, &facts(s));
    eprintln!("{s:?} {}", f["basis"]);
    assert_eq!(&result, expected, "{s:?} disagrees with hand calculation");
    result
}

// Reconstruct the release commitment from the independently authored rows,
// never from the operator's output, and check its byte framing as well.
fn expected_digest(rule: &DisclosureRule, manifest: &ReportManifest, expected: &[Value]) -> Digest {
    let header = serde_json::to_vec(&("frr.disclosure.header/v1", (rule, manifest))).unwrap();
    let mut preimage = b"frr.disclosure/v1\0".to_vec();
    preimage.extend_from_slice(blake3::hash(&header).as_bytes());
    preimage.extend_from_slice(&(expected.len() as u64).to_be_bytes());
    for row in expected {
        let mut bytes = serde_json::to_vec(row).unwrap();
        bytes.push(b'\n');
        preimage.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
        preimage.extend_from_slice(&bytes);
    }
    Digest::hash(&preimage)
}

#[test]
fn bound_operator_refuses_substituted_card() {
    let bound = || bind(Series::Puws, &[CUT]);
    let register = |card| DisclosureMirror::register(vec![(Box::new(bound()), card)]);
    let original = bound().card().clone();
    let exact = register(original.clone()).expect("original bound card");
    assert_eq!(exact.id(), Forward::register(vec![bound()]).unwrap().id());
    for field in [
        "schema",
        "process",
        "release",
        "qualification",
        "precomputed",
    ] {
        let mut forged = original.clone();
        match field {
            "schema" => {
                forged.input_schema = bind(Series::Road, &[CUT]).card().input_schema.clone()
            }
            "process" => forged.process += 1,
            "release" => forged.releases[0].delivered_ms += 1,
            "qualification" => forged.unverified.clear(),
            "precomputed" => {
                forged.coverage = PrefixCoverage::Exogenous(EvidenceCutId::from_digest(d(1)));
                forged
                    .precomputed
                    .insert(CUT, vec![b"private shipment\n".to_vec()]);
            }
            _ => unreachable!("enumerated substitution"),
        }
        assert!(
            matches!(register(forged), Err(RenderError::UnpinnedRule)),
            "generic registration accepted substituted {field}"
        );
        eprintln!("registration refused a different {field} under the PUWS identity");
    }
}

#[test]
fn operator_cards_complete() {
    let specs = catalogue().unwrap();
    assert_eq!(specs.len(), 13);
    // Pins cover the common sealed Shortline prefix and the thirteen
    // hand-authored answers. The parent e2e consumes the same references.
    let pins: std::collections::BTreeMap<Series, Digest> =
        serde_json::from_str(include_str!("../cards/operators/shortline_batches.json")).unwrap();
    assert_eq!(pins.len(), specs.len());
    let mut all = vec![];
    let mut inputs = vec![];
    let mut rules = vec![];
    let mut pins = BTreeSet::new();
    for c in &specs {
        let s = c.series;
        let op = bind(s, &[CUT]);
        let pin = op.contract().operator.digest();
        assert!(pins.insert(pin));
        assert_eq!(op.contract().source_instructions, c.snapshot().unwrap());
        assert_eq!(op.contract().analogue_of, c.source);
        assert!(!c.citation.is_empty() && !c.publication.is_empty() && !c.parity_case.is_empty());
        assert_eq!(
            format!("{:x}", Sha256::digest(fixture(s).as_bytes())),
            c.fixture_sha256
        );
        assert_eq!(op.card().input_schema.name(), c.input);
        assert_eq!(op.card().coverage, PrefixCoverage::Committed);
        assert!(op.card().parity.is_none());
        inputs.extend(frame(op.card(), &facts(s)));
        rules.push(op.contract().clone());
        all.push(op);
    }
    let mirror = Forward::register(all).unwrap();
    let (owner, sealed) = setup(&mirror);
    let clock = StepClock::default();
    let mut e = mirror
        .begin(&owner, &sealed, episode(Purpose::Discovery), &clock)
        .unwrap();
    let prefix = e.commit(e.prefix(), CUT, &inputs).unwrap();
    let mut digests = BTreeSet::new();
    for (c, rule) in specs.iter().zip(&rules) {
        assert_eq!(e.next_release(), Some(CUT));
        let batch = e.render(rule.operator, window(CUT), prefix).unwrap();
        batch.validate().unwrap();
        assert_eq!(batch.rule(), rule);
        assert_eq!(batch.manifest().renderer, mirror.id().digest());
        assert_eq!(batch.manifest().world, sealed.commitment().digest());
        assert_eq!(batch.manifest().committed_prefix, prefix.digest());
        assert!(
            batch
                .manifest()
                .unverified
                .iter()
                .any(|f| f.starts_with("OPEN-GEN-2"))
        );
        let expected = sample(c.series);
        let values = expected["expected"].as_array().unwrap();
        let reference = expected_digest(rule, batch.manifest(), values);
        assert_eq!(
            &rows(&batch),
            values,
            "{:?} in multi-operator world",
            c.series
        );
        assert_eq!(
            reference, pins[&c.series],
            "{:?} fixture commitment",
            c.series
        );
        assert_eq!(batch.digest(), reference);
        assert!(digests.insert(batch.digest()));
        eprintln!(
            "FORWARD_BATCH {}",
            json!({"series":c.series,"operator":rule.operator.digest(),"fixture_sha256":c.fixture_sha256,"snapshot":rule.source_instructions,"expected_digest":reference,"digest":batch.digest(),"origin":"synthetic","world":batch.origin().world,"renderer":batch.origin().renderer.0,"run_namespace":batch.origin().run_namespace.0})
        );
    }
    assert_eq!(e.next_release(), None);
    let profile = e.profile().unwrap();
    assert_eq!(profile.operators.len(), 13);
    assert!(profile.operators.values().all(|cost| cost.reports == 1));
    let mut q = mirror
        .begin(&owner, &sealed, episode(Purpose::Qualification), &clock)
        .unwrap();
    let p = q.commit(q.prefix(), CUT, &inputs).unwrap();
    for rule in rules {
        assert!(matches!(
            q.render(rule.operator, window(CUT), p),
            Err(RenderError::UnverifiedSemantics { .. })
        ));
    }
}

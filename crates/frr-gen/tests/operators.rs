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

include!("operators/fixture.rs");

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
fn expected_report(
    rule: &DisclosureRule,
    manifest: &ReportManifest,
    expected: &[Value],
) -> (Digest, Vec<u8>) {
    let header = serde_json::to_vec(&("frr.disclosure.header/v1", (rule, manifest))).unwrap();
    let mut preimage = b"frr.disclosure/v1\0".to_vec();
    preimage.extend_from_slice(blake3::hash(&header).as_bytes());
    preimage.extend_from_slice(&(expected.len() as u64).to_be_bytes());
    let mut payload = Vec::new();
    for row in expected {
        let mut bytes = serde_json::to_vec(row).unwrap();
        bytes.push(b'\n');
        preimage.extend_from_slice(&(bytes.len() as u64).to_be_bytes());
        preimage.extend_from_slice(&bytes);
        payload.extend_from_slice(&bytes);
    }
    (Digest::hash(&preimage), payload)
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
    let expected_batches: std::collections::BTreeMap<Series, Digest> =
        serde_json::from_str(include_str!("../cards/operators/shortline_batches.json")).unwrap();
    assert_eq!(expected_batches.len(), specs.len());
    let mut all = vec![];
    let mut inputs = vec![];
    let mut rules = vec![];
    let mut operator_ids = BTreeSet::new();
    for c in &specs {
        let s = c.series;
        let op = bind(s, &[CUT]);
        assert!(
            operator_ids.insert(op.contract().operator.digest()),
            "duplicate operator for {s:?}"
        );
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
    let desk = owner.grant(person(1), actor());
    let other = owner.grant(person(2), actor());
    let at = Tick::new(CUT + 2);
    let mut delivered_count = 0;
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
        let (reference, payload) = expected_report(rule, batch.manifest(), values);
        assert_eq!(
            &rows(&batch),
            values,
            "{:?} in multi-operator world",
            c.series
        );
        assert_eq!(
            reference, expected_batches[&c.series],
            "{:?} fixture commitment",
            c.series
        );
        assert_eq!(batch.digest(), reference);
        assert!(digests.insert(batch.digest()));

        // An issued batch isn't an authorization. The same desk role on a
        // different principal must receive nothing, even after publication.
        for (to, tick) in [(&other, at), (&desk, Tick::new(CUT + 1))] {
            assert_eq!(
                e.deliver(&batch, to, tick, None),
                Err(RenderError::OutOfScope),
                "{:?} reached the wrong principal or arrived early",
                c.series
            );
        }
        let delivered = e.deliver(&batch, &desk, at, None);
        match c.series {
            Series::Puws | Series::Tariffs => {
                assert_eq!(
                    delivered,
                    Err(RenderError::OutOfScope),
                    "{:?} bypassed distribution review",
                    c.series
                );
            }
            _ => {
                assert_eq!(
                    delivered.unwrap(),
                    payload,
                    "{:?} changed in transit",
                    c.series
                );
                delivered_count += 1;
            }
        }
        eprintln!(
            "FORWARD_BATCH {}",
            json!({"series":c.series,"operator":rule.operator.digest(),"fixture_sha256":c.fixture_sha256,"snapshot":rule.source_instructions,"expected_digest":reference,"digest":batch.digest(),"origin":"synthetic","world":batch.origin().world,"renderer":batch.origin().renderer.0,"run_namespace":batch.origin().run_namespace.0})
        );
    }
    assert_eq!(delivered_count, 11);
    eprintln!(
        "Shortline delivery at {} ms. {delivered_count} exact payloads, PUWS and tariffs withheld pending distribution review. Early and wrong-principal reads refused for all {}.",
        CUT + 2,
        specs.len()
    );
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

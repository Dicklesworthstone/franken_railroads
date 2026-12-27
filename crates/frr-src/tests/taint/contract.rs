//! BD-0029.2 cases 3–6. The expected union is computed from independent
//! source bits propagated through the DAG, never from Taint::join.
use super::*;
use frr_core::{ContentHash, lane::AttributionId};

const SECOND: &str = "SRC-CA-002";
const SEEDS: std::ops::RangeInclusive<u64> = 1..=1000;

fn sample(state: &mut u64, bound: usize) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    usize::try_from(*state % u64::try_from(bound).unwrap()).unwrap()
}

fn expected(bits: u8) -> Taint {
    let mut attribution = BTreeSet::new();
    let mut scopes = BTreeSet::new();
    for (bit, name) in [(1, "NARN, US DOT BTS"), (2, "© OpenStreetMap contributors")] {
        if bits & bit != 0 {
            attribution.insert(AttributionId::new(ContentHash::hash(name.as_bytes())));
        }
    }
    if bits & 4 != 0 {
        scopes.insert(partner(4));
    }
    if bits & 8 != 0 {
        scopes.insert(partner(5));
    }
    Taint::new(attribution, bits & 2 != 0, scopes)
}

#[test]
fn taint_dag_property() {
    let mut reg = registry();
    let other = entry(
        SECOND,
        Licence::PartnerDua(DuaId {
            partner: PartnerId::new(5),
            agreement: "DUA-5".into(),
        }),
        None,
    );
    reg.entries.insert(other.id.clone(), vec![other]);
    let origins = [NARN, OSM, PARTNER, SECOND];
    let mut coverage = [0usize; 16];
    let mut deep = 0;
    let mut wide = 0;
    for seed in SEEDS {
        let mut rng = seed;
        let mut nodes: Vec<(Readable, u8)> = origins
            .iter()
            .enumerate()
            .map(|(n, s)| (src(s), 1 << n))
            .collect();
        let depth = 1 + sample(&mut rng, 12);
        deep += usize::from(depth == 12);
        let mut previous = 0;
        for level in 0..depth {
            let start = nodes.len();
            for _ in 0..1 + sample(&mut rng, 4) {
                // One parent in the preceding level fixes the depth.
                let mut parents = BTreeSet::from([previous + sample(&mut rng, start - previous)]);
                let arity = 1 + sample(&mut rng, start.min(5));
                wide += usize::from(arity == 5);
                while parents.len() < arity {
                    parents.insert(sample(&mut rng, start));
                }
                let bits = parents.iter().fold(0u8, |mask, &i| mask | nodes[i].1);
                let principal = Principal::Recipe {
                    lane: LicenceLane::Open,
                    manifest: InputManifest {
                        inputs: parents.iter().map(|&i| nodes[i].0.clone()).collect(),
                    },
                };
                let observed = taint_of(&ReadSet::for_principal(&principal).unwrap(), &reg);
                assert_eq!(
                    observed,
                    expected(bits),
                    "seed {seed} level {level} parents {parents:?}"
                );
                assert_eq!(
                    observed.publishable_open(),
                    bits == 1,
                    "seed {seed} origins {bits:04b}"
                );
                assert_eq!(observed.internal_only(), bits & 2 != 0 && bits & 12 != 0);
                coverage[usize::from(bits)] += 1;
                let artifact = format!("graph-{seed}/node-{}", nodes.len());
                nodes.push((
                    Readable::Artifact(ArtifactRead {
                        artifact,
                        taint: observed,
                        lic8_metric: false,
                    }),
                    bits,
                ));
            }
            previous = start;
        }
    }
    eprintln!(
        "case 3 xorshift64 seeds 1..=1000 depth12={deep} fan_in5={wide} derived counts per origin set {coverage:?}"
    );
    assert!(deep > 0 && wide > 0);
    assert_eq!(coverage[0], 0);
    assert!(coverage[1..].iter().all(|&n| n > 0));
}

#[test]
fn tnet3_osm_tag_mutant() {
    // One tag chooses the reference route. No tag value is copied into
    // the result. The publication check must still reject it in Open.
    let osm = taint(&Principal::Recipe {
        lane: LicenceLane::ShareAlike,
        manifest: InputManifest {
            inputs: vec![src(OSM)],
        },
    });
    let tag = Readable::Artifact(ArtifactRead {
        artifact: "way/42/railway=rail".into(),
        taint: osm,
        lic8_metric: false,
    });
    let evaluate = |inputs| {
        taint(&Principal::Recipe {
            lane: LicenceLane::Open,
            manifest: InputManifest { inputs },
        })
    };
    let control = evaluate(vec![src(NARN)]);
    let changed = evaluate(vec![src(NARN), tag]);
    assert!(control.publishable_open());
    assert_eq!(changed, expected(3));
    assert!(!changed.publishable_open());
    eprintln!(
        "case 4 one OSM selection tag changed {:?} to {:?}; denied Open",
        control.lane(),
        changed.lane()
    );
}

pub(super) fn unused_capability() {
    let mut session = AgentSession {
        capabilities: vec![Capability {
            name: "open".into(),
            opens: vec![src(NARN)],
        }],
        used: vec![src(NARN)],
    };
    let before = taint(&Principal::AgentSession(session.clone()));
    assert!(before.publishable_open());
    session.capabilities.push(Capability {
        name: "map".into(),
        opens: vec![Readable::Store(Store::ShareAlike)],
    });
    let after = taint(&Principal::AgentSession(session));
    eprintln!(
        "case 5 unchanged value log, unused map store: {:?} -> {:?}",
        before.lane(),
        after.lane()
    );
    assert_eq!(after.attribution(), before.attribution());
    assert_eq!(after.lane(), LicenceLane::ShareAlike);
    assert!(!after.publishable_open());
}

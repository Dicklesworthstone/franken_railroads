//! BD-0107. The static half of PO-KERN-6 is checked on every kernel test run.
//! Handler declarations come from the source, independently of the TOML.

#[path = "zero_delay_registry/derive.rs"]
mod derive;
#[path = "zero_delay_registry/limits.rs"]
mod limits;

use frr_core::Digest;
use frr_kernel::EventKind::{self, Car, Net, Train, Yard};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const REGISTRY: &str = include_str!("../../../registries/zero_delay_edges.toml");

type Edge = (EventKind, EventKind);
type Edges = BTreeSet<Edge>;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Registry {
    edge: Vec<Row>,
    variant: Vec<Variant>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    from: EventKind,
    to: EventKind,
    variant: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Variant {
    name: String,
    measure: String,
}

#[derive(Debug, PartialEq, Eq)]
enum Problem {
    Missing(Edge),
    Extra(Edge),
    Duplicate(Edge),
    OutsideCycle(Edge),
    NoMeasure(Edge),
    ConflictingMeasures(Edge),
    ReusedMeasure(String),
    InvalidVariant(String),
    UnusedVariant(String),
}

fn bit(kind: EventKind) -> u16 {
    1 << (kind as u8)
}

impl Registry {
    fn read() -> Self {
        toml::from_str(REGISTRY).unwrap()
    }

    fn check(&self, declared: &Edges) -> Result<(), Problem> {
        let mut rows = BTreeMap::new();
        let mut reach = [0_u16; EventKind::ALL.len()];
        for row in &self.edge {
            let edge = (row.from, row.to);
            if rows.insert(edge, row.variant.as_str()).is_some() {
                return Err(Problem::Duplicate(edge));
            }
            reach[row.from as usize] |= bit(row.to);
        }
        for &pair in declared {
            if !rows.contains_key(&pair) {
                return Err(Problem::Missing(pair));
            }
        }
        for &pair in rows.keys() {
            if !declared.contains(&pair) {
                return Err(Problem::Extra(pair));
            }
        }
        let mut definitions = BTreeSet::new();
        for v in &self.variant {
            if v.name.trim().is_empty()
                || v.measure.trim().is_empty()
                || !definitions.insert(v.name.as_str())
            {
                return Err(Problem::InvalidVariant(v.name.clone()));
            }
        }

        // Transitive closure over ten declaration indices. Do not seed the
        // diagonal: only a nonempty path back to a vertex is a cycle.
        for via in EventKind::ALL {
            let following = reach[via as usize];
            for row in &mut reach {
                if *row & bit(via) != 0 {
                    *row |= following;
                }
            }
        }
        let mut component_variants = BTreeMap::new();
        let mut used = BTreeMap::new();
        for (edge @ (from, to), variant) in rows {
            if reach[to as usize] & bit(from) == 0 {
                if !variant.is_empty() {
                    return Err(Problem::OutsideCycle(edge));
                }
                continue;
            }
            if !definitions.contains(variant) {
                return Err(Problem::NoMeasure(edge));
            }
            // Mutually reachable vertices are exactly the members of this
            // component. Sharing only a downstream vertex cannot merge SCCs.
            let component = EventKind::ALL
                .into_iter()
                .filter(|&k| {
                    reach[from as usize] & bit(k) != 0 && reach[k as usize] & bit(from) != 0
                })
                .fold(0, |mask, k| mask | bit(k));
            if component_variants
                .insert(component, variant)
                .is_some_and(|v| v != variant)
            {
                return Err(Problem::ConflictingMeasures(edge));
            }
            if used
                .insert(variant, component)
                .is_some_and(|scc| scc != component)
            {
                return Err(Problem::ReusedMeasure(variant.to_owned()));
            }
        }
        for name in definitions {
            if !used.contains_key(name) {
                return Err(Problem::UnusedVariant(name.to_owned()));
            }
        }
        Ok(())
    }
}

fn row(from: EventKind, to: EventKind, variant: &str) -> Row {
    Row {
        from,
        to,
        variant: variant.into(),
    }
}

fn measure(name: &str) -> Variant {
    Variant {
        name: name.into(),
        measure: format!("number of remaining {name} in this cascade"),
    }
}

#[test]
fn registry_matches_handlers() {
    let handlers = derive::handlers();
    Registry::read().check(handlers).unwrap();
    let mut bytes = b"frr.kernel.zero-delay-edges/v1\0".to_vec();
    for &(from, to) in handlers {
        bytes.extend([from as u8, to as u8]);
    }
    eprintln!(
        "derived {handlers:?} digest {}, registry {}",
        Digest::hash(&bytes),
        Digest::hash(REGISTRY.as_bytes())
    );
}

#[test]
fn declaration_order_is_stable() {
    for (index, name) in [
        "Net",
        "Train",
        "Car",
        "Loco",
        "Yard",
        "Crew",
        "Decision",
        "Observe",
        "Exogenous",
        "Intervention",
    ]
    .into_iter()
    .enumerate()
    {
        let kind = EventKind::from_index(index as u8).unwrap();
        assert_eq!(kind as usize, index);
        assert_eq!(serde_json::to_value(kind).unwrap(), name);
    }
    for bad in [10, 255] {
        assert!(EventKind::from_index(bad).is_none());
    }
    for bad in ["Ready", "Fuel", "Unknown"] {
        let body = format!("[[edge]]\nfrom='{bad}'\nto='Yard'\nvariant=''\n");
        assert!(toml::from_str::<Registry>(&body).is_err());
    }
    eprintln!("all ten declaration indices agree and payload variants are excluded");
}

#[test]
fn registry_emptied_fails_ci() {
    let empty: Registry = toml::from_str("").unwrap();
    // Train precedes Yard in the stable declaration order. Check the
    // complete missing surface as well as the first reported omission.
    let handlers = derive::handlers();
    assert!(handlers.contains(&(Yard, Yard)));
    assert!(handlers.contains(&(EventKind::Exogenous, Train)));
    assert_eq!(empty.check(handlers), Err(Problem::Missing((Train, Train))));
    for &edge in handlers {
        assert_eq!(
            empty.check(&Edges::from([edge])),
            Err(Problem::Missing(edge))
        );
    }
    eprintln!("empty registry loses every declared reaction {handlers:?}");
}

#[test]
fn registry_missing_one_edge_fails_ci() {
    let mut registry = Registry::read();
    registry.edge.retain(|r| (r.from, r.to) != (Yard, Yard));
    assert_eq!(
        registry.check(derive::handlers()),
        Err(Problem::Missing((Yard, Yard)))
    );
    eprintln!("missing Yard -> Yard detected independently of retained variant");
}

#[test]
fn registry_extra_edge_fails_ci() {
    let mut registry = Registry::read();
    registry.edge.push(row(Net, Train, ""));
    assert_eq!(
        registry.check(derive::handlers()),
        Err(Problem::Extra((Net, Train)))
    );
    eprintln!("registry-only Net -> Train rejected");
}

#[test]
fn planted_zero_delay_loop() {
    let graph = Edges::from([(Net, Train), (Train, Net)]);
    let mut registry = Registry {
        edge: vec![row(Net, Train, ""), row(Train, Net, "")],
        variant: vec![],
    };
    assert_eq!(
        registry.check(&graph),
        Err(Problem::NoMeasure((Net, Train)))
    );
    for row in &mut registry.edge {
        row.variant = "occupied_units".into();
    }
    assert_eq!(
        registry.check(&graph),
        Err(Problem::NoMeasure((Net, Train)))
    );
    registry.variant.push(measure("occupied_units"));
    registry.check(&graph).unwrap();
    registry.variant.push(measure("requests"));
    registry.edge[1].variant = "requests".into();
    assert_eq!(
        registry.check(&graph),
        Err(Problem::ConflictingMeasures((Train, Net)))
    );
    eprintln!("two-node cycle requires a single defined measure shared by both edges");
}

#[test]
fn self_loop_needs_variant() {
    let graph = Edges::from([(Net, Net)]);
    let mut registry = Registry {
        edge: vec![row(Net, Net, "")],
        variant: vec![],
    };
    assert_eq!(registry.check(&graph), Err(Problem::NoMeasure((Net, Net))));
    registry.edge[0].variant = "units".into();
    registry.variant.push(measure("units"));
    registry.check(&graph).unwrap();
    registry.variant[0].measure = " ".into();
    assert_eq!(
        registry.check(&graph),
        Err(Problem::InvalidVariant("units".into()))
    );
    eprintln!("self-loop cannot omit its measure or use whitespace");
}

#[test]
fn acyclic_edge_has_empty_variant() {
    let graph = Edges::from([(Net, Net), (Net, Train), (Train, Car), (Car, Train)]);
    let mut registry = Registry {
        edge: vec![
            row(Net, Net, "units"),
            row(Net, Train, "units"),
            row(Train, Car, "cars"),
            row(Car, Train, "cars"),
        ],
        variant: vec![measure("units"), measure("cars")],
    };
    assert_eq!(
        registry.check(&graph),
        Err(Problem::OutsideCycle((Net, Train)))
    );
    registry.edge[1].variant.clear();
    registry.check(&graph).unwrap();
    registry.edge[0].variant = "cars".into();
    assert_eq!(
        registry.check(&graph),
        Err(Problem::ReusedMeasure("cars".into()))
    );
    eprintln!("one-way bridge between two cyclic SCCs carries no variant");
}

#[test]
fn malformed_registry_cannot_hide_an_edge() {
    let mut registry = Registry::read();
    let graph = registry.edge.iter().map(|r| (r.from, r.to)).collect();
    registry.edge.push(row(Yard, Yard, ""));
    assert_eq!(
        registry.check(&graph),
        Err(Problem::Duplicate((Yard, Yard)))
    );
    registry.edge.pop();
    registry.variant.push(measure("unused"));
    assert_eq!(
        registry.check(&graph),
        Err(Problem::UnusedVariant("unused".into()))
    );
    registry.variant.push(measure("unused"));
    assert_eq!(
        registry.check(&graph),
        Err(Problem::InvalidVariant("unused".into()))
    );
    assert!(toml::from_str::<Registry>("unexpected=[]").is_err());
    eprintln!("duplicates, orphaned measures and unknown fields rejected");
}

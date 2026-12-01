use frr_gen::{generate_topology, routes::PhysicalRoutes};
use frr_net_schema::AnchorId;
use std::collections::BTreeMap;

#[test]
fn paths_replay_on_physical_links_and_agree_with_relaxation() {
    for card in ["shortline-mini/v1", "shortline/v1"] {
        for seed in [0, 42, u64::MAX] {
            let topology = generate_topology(card, seed).unwrap();
            // Independent full-edge relaxation, including reverse traversal.
            let by_id: BTreeMap<_, _> = topology.links.iter().map(|l| (l.id, l)).collect();
            let mut dist = BTreeMap::from([(topology.yard, 0_u128)]);
            for _ in 1..topology.graph.anchors().len() {
                for link in &topology.links {
                    for (a, b) in [(link.from, link.to), (link.to, link.from)] {
                        if let Some(&d) = dist.get(&a) {
                            let total = d + u128::from(link.length.get());
                            let entry = dist.entry(b).or_insert(total);
                            *entry = (*entry).min(total);
                        }
                    }
                }
            }
            let paths = PhysicalRoutes::from_topology(&topology, topology.yard).unwrap();
            assert_eq!(dist.len(), topology.graph.anchors().len());
            for (&dest, &expected) in &dist {
                let path = paths.path_to(dest).unwrap();
                let mut at = topology.yard;
                let mut sum = 0;
                for id in path.links {
                    let link = by_id[&id];
                    if at == link.from {
                        at = link.to;
                    } else {
                        assert_eq!(at, link.to, "discontinuous physical route");
                        at = link.from;
                    }
                    sum += u128::from(link.length.get());
                }
                assert_eq!((at, sum, path.distance_mm), (dest, expected, expected));
            }
            let absent = (0..)
                .map(AnchorId::new)
                .find(|id| !dist.contains_key(id))
                .unwrap();
            assert!(paths.path_to(absent).is_none());
            assert!(PhysicalRoutes::from_topology(&topology, absent).is_none());
        }
    }
}

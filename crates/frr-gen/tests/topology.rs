use frr_gen::{GenerationError, LinkKind, SpurApproach, generate_topology};
use frr_net_schema::{AnchorId, Graph, TopologyLineage};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn both_cards_build_connected_networks_with_named_facilities() {
    for (card, n, miles, sidings) in [("shortline-mini/v1", 3, 16, 1), ("shortline/v1", 12, 60, 4)]
    {
        for seed in [0, 17, u64::MAX] {
            let world = generate_topology(card, seed).unwrap();
            assert_eq!(world.customers.len(), n);
            assert_eq!(world.graph.spans().len(), world.links.len());
            assert_eq!(world.graph.edges().len(), world.links.len());
            assert_eq!(
                Graph::from_bytes(&world.graph.canonical_bytes()).unwrap(),
                world.graph
            );
            let mut neighbours: BTreeMap<AnchorId, Vec<AnchorId>> = BTreeMap::new();
            let mut main_length = 0;
            let mut tracks = 0;
            for (span, link) in world.graph.spans().iter().zip(&world.links) {
                assert_eq!(
                    (span.link().link, span.length(), span.track()),
                    (link.id, link.length, link.track)
                );
                neighbours.entry(link.from).or_default().push(link.to);
                neighbours.entry(link.to).or_default().push(link.from);
                assert!(link.length.get() > 0);
                match link.kind {
                    LinkKind::Main => main_length += link.length.get(),
                    LinkKind::PassingSiding => tracks += 1,
                    LinkKind::CustomerSpur => {
                        assert!(world.customers.contains(&link.to));
                        assert!(link.spur_approach.is_some());
                        if n == 12 && link.to == world.customers[3] {
                            assert_eq!(link.spur_approach, Some(SpurApproach::Facing));
                        }
                    }
                    LinkKind::YardLead => assert_eq!(link.from, world.yard),
                    LinkKind::InterchangeLead => assert_eq!(link.to, world.interchange),
                }
            }
            assert_eq!(main_length, miles * 1_609_344);
            if n == 3 {
                assert!(world.links.iter().map(|l| l.length.get()).sum::<u64>() <= 20 * 1_609_344);
            }
            assert_eq!(tracks, sidings);
            assert_eq!(
                world.links.len() + 1 - world.graph.anchors().len(),
                sidings,
                "one cycle per siding"
            );
            let mut visited = BTreeSet::new();
            let mut stack = vec![world.yard];
            while let Some(anchor) = stack.pop() {
                if visited.insert(anchor) {
                    stack.extend(neighbours[&anchor].iter().copied());
                }
            }
            assert_eq!(visited.len(), world.graph.anchors().len());
            for anchor in std::iter::once(&world.interchange).chain(&world.customers) {
                assert_eq!(
                    neighbours[anchor].len(),
                    1,
                    "facility must terminate one lead"
                );
                assert!(visited.contains(anchor));
            }
        }
    }
}

#[test]
fn seed_changes_layout_and_parameter_card_changes_lineage() {
    let first = generate_topology("shortline-mini/v1", 91).unwrap();
    let repeat = generate_topology("gen:shortline-mini/v1", 91).unwrap();
    assert_eq!(first, repeat);
    assert_eq!(first.digest(), repeat.digest());
    let second = generate_topology("shortline-mini/v1", 92).unwrap();
    let lengths = |g: &frr_gen::GeneratedTopology| {
        let mut lengths: Vec<_> = g
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Main)
            .map(|l| l.length.get())
            .collect();
        lengths.sort_unstable();
        lengths
    };
    assert_eq!(first.lineage, second.lineage);
    assert_ne!(
        lengths(&first),
        lengths(&second),
        "the seed must move the actual junctions"
    );
    assert_ne!(first.digest(), second.digest());
    let full = generate_topology("shortline/v1", 91).unwrap();
    match (&first.lineage, &full.lineage) {
        (
            TopologyLineage::Generated {
                grammar: a,
                parameters: p,
            },
            TopologyLineage::Generated {
                grammar: b,
                parameters: q,
            },
        ) => {
            assert_eq!(a, b);
            assert_ne!(p, q);
        }
        _ => panic!("both layouts must have generated lineage"),
    }
}

#[test]
fn unknown_cards_are_refused() {
    assert_eq!(
        generate_topology("real/corridor", 0),
        Err(GenerationError::UnknownCard("real/corridor".into()))
    );
}

#[test]
fn physical_digest_binds_routing_inputs_and_customer_roles() {
    let original = generate_topology("shortline-mini/v1", 33).unwrap();
    let mut geometry = original.clone();
    geometry.links[0].length = frr_core::quantity::Mm::new(1);
    assert_ne!(original.digest(), geometry.digest());
    let mut order = original.clone();
    order.customers.swap(0, 1);
    assert_ne!(original.digest(), order.digest());
    let mut switches = original.clone();
    let spur = switches
        .links
        .iter_mut()
        .find(|link| link.kind == LinkKind::CustomerSpur)
        .unwrap();
    spur.spur_approach = None;
    assert_ne!(original.digest(), switches.digest());
}

#[test]
fn mini_seed_zero_matches_independent_philox_lengths() {
    // Independent integer evaluation of the registered v1 counter layout.
    let world = generate_topology("shortline-mini/v1", 0).unwrap();
    let mut lengths: Vec<_> = world
        .links
        .iter()
        .filter(|l| l.kind == LinkKind::Main)
        .map(|l| l.length.get())
        .collect();
    lengths.sort_unstable();
    assert_eq!(
        lengths,
        [460237, 460237, 5262773, 5701224, 6524766, 7340267]
    );
    for (customer, expected) in world.customers.iter().zip([235211, 312020, 281401]) {
        let lead = world.links.iter().find(|l| l.to == *customer).unwrap();
        assert_eq!(lead.length.get(), expected);
    }
}

#[test]
fn c4_cannot_gain_a_local_runaround_from_the_placement_draw() {
    for seed in 0..32 {
        let world = generate_topology("shortline/v1", seed).unwrap();
        let spur = world
            .links
            .iter()
            .find(|l| l.to == world.customers[3])
            .unwrap();
        let adjacent: BTreeSet<_> = world
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::Main)
            .filter_map(|l| {
                if l.from == spur.from {
                    Some(l.to)
                } else if l.to == spur.from {
                    Some(l.from)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(adjacent.len(), 2);
        assert!(
            world
                .links
                .iter()
                .filter(|l| l.kind == LinkKind::PassingSiding)
                .all(|s| !(adjacent.contains(&s.from) && adjacent.contains(&s.to))),
            "C4 has a parallel path immediately around its turnout on seed {seed}"
        );
    }
}

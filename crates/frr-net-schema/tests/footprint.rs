//! BD-0066. The packet comes from the Iowa producer test. Synthetic
//! modifications below exercise the structural checks only.
use frr_core::{Digest, quantity::Mm};
use frr_net_schema::{
    AnchorId, Graph, TrackSlot,
    opening::{Measured, MesoOpening, OpeningFault},
};

fn iowa() -> MesoOpening {
    MesoOpening::from_bytes(include_bytes!("../../../fixtures/net/linkage/roadbed.json")).unwrap()
}

fn decoded(input: &MesoOpening) -> (Graph, Measured<'_>) {
    let pin: Digest = "e30531c7c37f9b8f3d496b7b2db8689ad5cc1279f8636ba8aa1b2cf5c8563d0d"
        .parse()
        .unwrap();
    let (request, receipt) = input.resolve_inputs(pin).unwrap();
    assert_eq!(input.graph_root(), receipt.merkle_root);
    input.decode_measured(&request, &receipt).unwrap()
}

#[test]
fn measured_native_sections_preserve_carrier_chainage() {
    let packet = iowa();
    let (record, measured) = decoded(&packet);
    let graph = measured.graph();
    assert!(record.spans().is_empty());
    assert_eq!(record.canonical_bytes(), packet.graph);
    assert_eq!(graph.edges(), record.edges());
    assert_eq!(graph.anchors(), record.anchors());
    assert_eq!(graph.spans().len(), 6);
    assert_ne!(graph.digest(), record.digest());
    let parts = measured.intervals();
    assert_eq!(parts.len(), 7);
    assert_eq!(
        parts.iter().map(|s| s.native.length_mm).sum::<u64>(),
        29_434_581
    );
    assert_eq!(
        parts.iter().map(|s| s.observations.len()).sum::<usize>(),
        16
    );
    assert_eq!(parts.iter().filter(|s| s.tracks().is_none()).count(), 2);
    for span in graph.spans() {
        let mut end = Mm::ZERO;
        let mut observations = Vec::new();
        for cut in parts.iter().filter(|s| s.link == span.link()) {
            assert_eq!(end, cut.start);
            assert_eq!(cut.end.get() - cut.start.get(), cut.native.length_mm);
            observations.extend_from_slice(cut.observations);
            end = cut.end;
        }
        let link = packet
            .support
            .iter()
            .find(|l| l.link == span.link().link.to_bytes())
            .unwrap();
        assert_eq!(span.link().geometry_version.digest(), link.geometry);
        assert_eq!(span.track(), TrackSlot::Corridor);
        assert_eq!(observations, link.crossing_mm);
        assert_eq!(end, span.length());
    }
    assert!(!parts[1].native.forward);
    assert_eq!(
        parts[1].native_offset(Mm::new(101_733)),
        Some(Mm::new(614_665))
    );
    assert_eq!(parts[1].native_offset(Mm::new(716_399)), None);
    assert_eq!(parts[5].native.county_fips.as_deref(), Some("19127"));
    assert_eq!(parts[6].native.county_fips.as_deref(), Some("19171"));
    assert_eq!(parts[5].end, Mm::new(738_604));
    assert_eq!(parts[6].end, Mm::new(17_482_700));
    assert_eq!(parts[6].native_offset(Mm::new(738_604)), Some(Mm::ZERO));
    println!("6 spans, 7 native sections, 29,434,581 mm, 16 observations, 2 unknown track counts");
}

#[test]
fn crossing_at_geographic_seam_counts_once() {
    let mut packet = iowa();
    let (req, receipt) = packet.resolve_inputs(packet.commitment().unwrap()).unwrap();
    let observations = &mut packet.support[5].crossing_mm;
    observations[0] = 738_603;
    observations[1] = 738_604;
    *observations.last_mut().unwrap() = 17_482_700;
    let (_, m) = packet.decode_measured(&req, &receipt).unwrap();
    let slices = m.intervals();
    assert_eq!(slices[5].observations, [738_603]);
    assert_eq!(slices[6].observations[0], 738_604);
    assert_eq!(slices[6].observations.last(), Some(&17_482_700));
    assert_eq!(slices[6].observations.len(), 10);
    for i in 0..7 {
        let mut bad = packet.clone();
        match i {
            0 => bad.support[0].sections[0].length_mm = 0,
            1 => bad.support[5].sections[1].length_mm = u64::MAX,
            2 => bad.support[5].crossing_mm[10] += 1,
            3 => bad.support[5].crossing_mm.swap(0, 1),
            4 => bad.support[5].sections[1].arc = 359486,
            5 => bad.support.swap(0, 1),
            _ => bad.support[0].sections[0].country = "CA".into(),
        }
        assert_eq!(
            bad.decode_measured(&req, &receipt).unwrap_err(),
            OpeningFault::Coverage,
            "case {i}"
        );
    }
    println!("Half-open cuts, inclusive terminal observation and seven malformed support controls");
}

#[test]
fn coverage_filters_require_evidence_across_native_sections() {
    use frr_net_schema::opening::LinkFilter::*;
    let mut packet = iowa();
    let (req, rec) = packet.resolve_inputs(packet.commitment().unwrap()).unwrap();
    let single = SingleOwnerMain {
        min_observations: 2.try_into().unwrap(),
    };
    let sparse = Sparse {
        max_observations: 0,
    };
    let eligible = |p: &MesoOpening, f| p.decode_measured(&req, &rec).unwrap().1.eligible(f);
    let span = decoded(&packet).1.graph().spans()[5].link();
    assert_eq!(eligible(&packet, single).unwrap(), [span]);
    assert!(eligible(&packet, Owners(&[])).unwrap().is_empty());
    assert_eq!(eligible(&packet, Shared).unwrap().len(), 1);
    assert_eq!(eligible(&packet, sparse).unwrap().len(), 3);
    let last = &mut packet.support[5].sections[1];
    last.rights.push("UP".into());
    assert_eq!(eligible(&packet, single).unwrap(), [span]);
    assert_eq!(eligible(&packet, Shared).unwrap().len(), 1);
    packet.support[5].sections[1].rights.push("TEST".into());
    assert!(eligible(&packet, single).unwrap().is_empty());
    assert_eq!(eligible(&packet, Shared).unwrap().len(), 2);
    packet.support[5].sections[1].rights.clear();
    packet.support[5].sections[1].owners = vec!["TEST".into()];
    assert!(eligible(&packet, single).unwrap().is_empty());
    assert!(!eligible(&packet, Owners(&["UP"])).unwrap().contains(&span));
    assert_eq!(
        eligible(&packet, Shared).unwrap().len(),
        1,
        "successive owners along a link do not establish shared use"
    );
    packet.linkage = None;
    for filter in [sparse, single] {
        assert_eq!(eligible(&packet, filter), Err(OpeningFault::Coverage));
    }
    println!(
        "Checked distinct marks, successive owners, whole-link evidence and omitted inventory"
    );
}

#[test]
fn omitted_junction_preserves_orientation_and_parallel_links() {
    let packet = iowa();
    let (_, m) = decoded(&packet);
    let clean = m.report(None).unwrap();
    let graph = m.graph();
    let inherited = graph.digest();
    let edges = graph.edges();
    assert_eq!(clean.graph, *graph);
    assert!(clean.endpoints.iter().all(|e| e.physical == e.reported));
    let (id, a, b) = edges[0];
    assert_eq!(
        edges.iter().filter(|(_, u, v)| *u == a || *v == a).count(),
        3
    );
    let other = m.report(Some((id, a))).unwrap();
    assert_eq!(other, m.report(Some((id, a))).unwrap());
    assert_ne!(other.alignment, clean.alignment);
    assert_ne!(other.graph.digest(), inherited);
    assert_eq!(graph.digest(), inherited);
    assert_eq!(other.graph.spans(), graph.spans());
    assert_eq!(other.graph.anchors().len(), graph.anchors().len() + 1);
    assert_eq!(&other.graph.edges()[1..], &edges[1..]);
    assert_eq!(other.graph.edges()[0].2, b);
    assert_eq!(other.endpoints[0].physical, [a.to_bytes(), b.to_bytes()]);
    assert_eq!(
        other.endpoints[0].reported[0],
        other.graph.edges()[0].1.to_bytes()
    );
    assert_eq!(&other.endpoints[1..], &clean.endpoints[1..]);
    assert_eq!(other.graph.edges()[1].1, other.graph.edges()[3].1);
    assert_eq!(other.graph.edges()[1].2, other.graph.edges()[3].2);
    assert_ne!(other.graph.edges()[1].0, other.graph.edges()[3].0);
    for miss in [
        (id, b),
        (id, AnchorId::new(0)),
        (edges[1].0, edges[1].1),
        (edges[4].0, a),
    ] {
        assert_eq!(m.report(Some(miss)), Err(OpeningFault::Scope));
    }
    println!(
        "One leg at the junction separated, parallel links retained, scorer can reopen both ends"
    );
}

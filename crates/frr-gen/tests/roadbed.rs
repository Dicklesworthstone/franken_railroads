//! BD-0066. The producer test roadbed_opening_replays_authorized_meso_record
//! recreates this exact packet from the Iowa excerpts. Its permissions and
//! finite crossing sample are fixtures, never a public-network admission.
use frr_core::{
    Digest,
    key::TruthFamilyId,
    lane::{LicenceLane, Taint},
    money::Jurisdiction,
    time::{ScenarioEpoch, UtcMillis},
};
use frr_gen::world::{
    DisclosureMirrorId, RegimeVersionId, ScenarioCardSetId, TopologySpec, WorldError, WorldSpec,
    WorldUse,
};
use frr_net_schema::{
    AttestationRef, Determinism, Graph, TopologyLineage,
    opening::{MesoOpening, OpeningFault},
};

#[path = "roadbed/movement.rs"]
mod movement;

const IOWA: &[u8] = include_bytes!("../../../fixtures/net/linkage/roadbed.json");

fn input() -> MesoOpening {
    MesoOpening::from_bytes(IOWA).unwrap()
}

fn pin() -> Digest {
    "e30531c7c37f9b8f3d496b7b2db8689ad5cc1279f8636ba8aa1b2cf5c8563d0d"
        .parse()
        .unwrap()
}

fn spec(topology: TopologySpec) -> WorldSpec {
    let TopologySpec::NarnInference { projection, .. } = &topology else {
        panic!("expected a Roadbed opening")
    };
    WorldSpec {
        condition_on: projection.evidence_cut,
        topology,
        use_case: WorldUse::InferenceKnownAnswers,
        truth_family: TruthFamilyId::new_checked("gen:iowa/v1").unwrap(),
        scenario_cards: ScenarioCardSetId::from_digest(Digest::hash(b"fixture cards")),
        jurisdictions: vec![Jurisdiction::Us],
        regimes: vec![RegimeVersionId::from_digest(Digest::hash(
            b"fixture regime",
        ))],
        epoch: ScenarioEpoch::new(UtcMillis::new(0), Digest::hash(b"fixture clock")),
        horizon_ms: 86_400_000,
        disclosure: DisclosureMirrorId::from_digest(Digest::hash(b"fixture mirror")),
    }
}

#[test]
fn graph_verifies_against_receipt() {
    let mut packet = input();
    let (request, receipt) = packet.resolve_inputs(pin()).unwrap();
    let (topology, graph) = TopologySpec::narn(&packet, pin()).unwrap();
    assert_eq!(receipt.merkle_root, packet.graph_root());
    assert_eq!(graph.canonical_bytes(), packet.graph);
    assert_eq!(graph.edges().len(), 6);
    assert_eq!(receipt.det, Determinism::D0);
    assert_eq!(
        TopologySpec::narn(&input(), pin()).unwrap(),
        (topology, graph.clone())
    );

    // Reverse the incidence of a non-loop. Decoding and every support
    // check still succeed. Only verification of the graph bytes can tell.
    let mut edges = graph.edges().to_vec();
    let (_, a, b) = &mut edges[0];
    assert_ne!(a, b);
    std::mem::swap(a, b);
    let reversed = Graph::new(graph.level(), graph.anchors().to_vec(), edges, vec![]).unwrap();
    packet.graph = reversed.canonical_bytes();
    assert_eq!(packet.commitment().unwrap(), pin());
    assert_eq!(packet.decode_support(&request, &receipt).unwrap(), reversed);
    assert_ne!(packet.graph_root(), receipt.merkle_root);
    assert_eq!(
        TopologySpec::narn(&packet, pin()),
        Err(OpeningFault::GraphIntegrity)
    );

    // A one-byte flip in the first LinkId still decodes as a canonical
    // graph. Reject at the Merkle check before interpreting its new ID.
    packet.graph = graph.canonical_bytes();
    let link = packet.support[0].link;
    let pos = packet
        .graph
        .windows(link.len())
        .position(|w| w == link)
        .unwrap();
    packet.graph[pos + link.len() - 1] ^= 1;
    assert_ne!(Graph::from_bytes(&packet.graph).unwrap(), graph);
    assert_eq!(packet.commitment().unwrap(), pin());
    assert_eq!(
        TopologySpec::narn(&packet, pin()),
        Err(OpeningFault::GraphIntegrity)
    );
    println!(
        "D0 Iowa graph opened twice. Reversed incidence and one-byte substitution rejected under {}",
        receipt.digest()
    );
}

#[test]
fn admissions_resolve_through_receipt() {
    let source = input();
    let (_, receipt) = source.resolve_inputs(pin()).unwrap();
    assert_eq!(receipt.snapshots.len(), 3);
    assert!(
        matches!(&receipt.topology_lineage, TopologyLineage::RealAdjacency { snapshots } if snapshots.len() == 2)
    );
    for member in 0..2 {
        let mut missing = source.clone();
        missing.members[member].admission = Digest::hash(b"not in the manifest");
        // Re-pinning the outer packet cannot add an unconsumed admission.
        assert_eq!(
            TopologySpec::narn(&missing, missing.commitment().unwrap()),
            Err(OpeningFault::Admission)
        );
    }
    let mut missing = source.clone();
    missing.linkage.as_mut().unwrap().crossings = None;
    assert_eq!(
        TopologySpec::narn(&missing, pin()),
        Err(OpeningFault::Admission)
    );
    let mut duplicate = source.clone();
    duplicate
        .linkage
        .as_mut()
        .unwrap()
        .crossings
        .as_mut()
        .unwrap()
        .admission = source.members[0].admission;
    assert_eq!(
        TopologySpec::narn(&duplicate, pin()),
        Err(OpeningFault::Admission)
    );
    println!("Lines, nodes and separate Form 71 read bound to the frozen record");
}

#[test]
fn reattestation_needs_new_commitment() {
    let mut packet = input();
    let (old, graph) = TopologySpec::narn(&packet, pin()).unwrap();
    let (_, mut receipt) = packet.resolve_inputs(pin()).unwrap();
    receipt.attestations.push(AttestationRef::new(
        Digest::hash(b"another junction reading"),
        1,
    ));
    packet.receipt = receipt.canonical_bytes();
    assert_eq!(packet.graph_root(), receipt.merkle_root);
    assert_eq!(
        TopologySpec::narn(&packet, pin()),
        Err(OpeningFault::InputCommitment)
    );
    let fresh = packet.commitment().unwrap();
    let (new, same) = TopologySpec::narn(&packet, fresh).unwrap();
    assert_eq!(graph, same);
    assert_ne!(spec(old).digest().unwrap(), spec(new).digest().unwrap());
    println!("New attestation changes input and world fingerprints with unchanged adjacency");
}

#[test]
fn footprint_strata_sampled() {
    use frr_gen::world::FootprintSample;
    let packet = input();
    let (spec, record, measured) = TopologySpec::measured(&packet, pin()).unwrap();
    assert_eq!(TopologySpec::narn(&packet, pin()).unwrap(), (spec, record));
    let link = |i: usize| measured.intervals()[i].link;
    let sample =
        |n| FootprintSample::select(&measured, &["CIC"], 2.try_into().unwrap(), n).unwrap();
    let first = sample(0);
    assert_eq!(first, sample(0));
    assert_eq!(first.shared, Some(link(1)));
    assert_eq!(first.crossing_rich, Some(link(5)));
    assert_eq!(first.short_line, Some(link(4)));
    assert_eq!(first.sparse, Some(link(0)));
    assert_eq!(sample(1).sparse, Some(link(2)));
    assert_eq!(sample(2).sparse, Some(link(3)));
    assert_eq!(sample(3), first);
    let none = FootprintSample::select(&measured, &[], 12.try_into().unwrap(), usize::MAX).unwrap();
    assert_eq!(none.short_line, None);
    assert_eq!(none.crossing_rich, None);
    assert_eq!(none.shared, first.shared);
    assert!(none.sparse.is_some());
    println!("Shared DAIR/BNSF, 11 UP observations, assumed CIC short line, three sparse links");
}

#[test]
fn route_vs_track_mile_denominators() {
    use frr_core::quantity::{Kg, KgMm, Mm};
    use frr_gen::movement::accounting::{
        SupportInterval, SupportTotals, account_movements_with_coverage,
    };
    use frr_net_schema::{
        SpanRef, TrackSlot,
        opening::{CountyKey, StateKey},
    };

    let packet = input();
    let (_, _, measured) = TopologySpec::measured(&packet, pin()).unwrap();
    let parts = measured.intervals();
    let [_, _, siding, lead, _, before, after] = parts else {
        panic!("expected seven Iowa source sections");
    };
    assert_eq!(before.link, after.link);
    assert_eq!(before.end, after.start);
    assert_eq!(after.start, Mm::new(738_604));
    let seam = after.start.get();
    let pass = |link, start, end, kg| {
        (
            SpanRef::linear(link, Mm::new(start), Mm::new(end), TrackSlot::Corridor).unwrap(),
            Kg::new(kg),
        )
    };
    let trains = [
        pass(before.link, seam - 15, seam + 21, 111),
        pass(before.link, seam - 7, seam + 3, 5),
        pass(siding.link, 0, 8, 19),
        pass(lead.link, 4, 9, 7),
    ];
    // Fixture mileage policy only. The five designated main sections count
    // as route even when idle. The two other sections have unknown counts.
    let on_route = |arc| matches!(arc, 359486 | 534084 | 360314 | 360291 | 358906);
    let by_county = account_movements_with_coverage(
        parts
            .iter()
            .rev()
            .map(|p| SupportInterval::roadbed(p.native.county_key(), p, on_route(p.native.arc))),
        trains,
    )
    .unwrap();
    let by_state = account_movements_with_coverage(
        parts
            .iter()
            .map(|p| SupportInterval::roadbed(p.native.state_key(), p, on_route(p.native.arc))),
        trains,
    )
    .unwrap();
    let ia = StateKey {
        country: "US",
        state: Some("IA"),
    };
    let county = |code| {
        by_county[&CountyKey {
            state: ia,
            county_fips: Some(code),
        }]
    };
    let exact = |mass, route, track, unknown| SupportTotals {
        mass_distance: KgMm::new(mass),
        route_length: Mm::new(route),
        track_length: Mm::new(track),
        uncounted_length: Mm::new(unknown),
    };
    assert_eq!(by_state.len(), 1);
    assert_eq!(by_county.len(), 4);
    assert_eq!(county("19103"), exact(0, 6_483_711, 6_483_711, 0));
    assert_eq!(
        county("19127"),
        exact(15 * 111 + 7 * 5, 738_604, 1_477_208, 0)
    );
    assert_eq!(county("19149"), exact(5 * 7, 716_398, 716_398, 717_590));
    assert_eq!(
        county("19171"),
        exact(21 * 111 + 3 * 5 + 8 * 19, 19_195_169, 38_390_338, 1_583_109)
    );
    assert_eq!(
        county("19127").complete_track_length(),
        Some(Mm::new(1_477_208))
    );
    assert_eq!(county("19171").complete_track_length(), None);
    assert_eq!(
        by_state[&ia],
        exact(4_233, 27_133_882, 47_067_655, 2_300_699)
    );
    assert_eq!(by_state[&ia].complete_track_length(), None);
    assert_eq!(
        by_county
            .values()
            .map(|c| c.mass_distance.get())
            .sum::<i128>(),
        by_state[&ia].mass_distance.get()
    );
    println!(
        "Iowa fixture. Two boundary traversals plus siding and lead. {by_state:?} {by_county:?}"
    );
}

#[test]
fn county_accumulator_preserves_a_unit_above_the_binary64_limit() {
    use frr_core::quantity::{Kg, Mm};
    use frr_gen::movement::accounting::{
        MileageCoverage, SupportInterval, account_movements_with_coverage,
    };
    use frr_net_schema::{
        SpanRef, TrackSlot,
        opening::{CountyKey, StateKey},
    };
    let packet = input();
    let (_, _, measured) = TopologySpec::measured(&packet, pin()).unwrap();
    let link = measured.intervals()[0].link;
    // Synthetic arithmetic stress, not the jurisdiction of this Iowa arc.
    let county = |state| CountyKey {
        state: StateKey {
            country: "US",
            state: Some(state),
        },
        county_fips: Some("001"),
    };
    let section = |support, start| {
        (
            SupportInterval {
                link,
                support,
                start: Mm::new(start),
                end: Mm::new(start + 1),
                track_count: 1,
            },
            MileageCoverage::RouteAndTrack,
        )
    };
    let pass = |start, kg| {
        (
            SpanRef::linear(
                link,
                Mm::new(start),
                Mm::new(start + 1),
                TrackSlot::Corridor,
            )
            .unwrap(),
            Kg::new(kg),
        )
    };
    let cuts = [section(county("NE"), 1), section(county("IA"), 0)];
    let trips = [pass(0, 1 << 53), pass(1, 17), pass(0, 1)];
    let rows = account_movements_with_coverage(cuts, trips).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[&county("IA")].mass_distance.get(),
        9_007_199_254_740_993
    );
    assert_eq!(rows[&county("NE")].mass_distance.get(), 17);
    assert_eq!(
        rows,
        account_movements_with_coverage(cuts, trips.into_iter().rev()).unwrap()
    );
    eprintln!("IA/001 retained 2^53 + 1 kg·mm independently of NE/001 and traversal order");
}

#[test]
fn native_geography_retains_unknowns_and_geometry() {
    use frr_core::{
        ContentHash,
        quantity::{Kg, Mm},
    };
    use frr_gen::movement::accounting::{
        AccountingError, SupportInterval, account_movements_with_coverage,
    };
    use frr_net_schema::{
        GeometryVersionId, LinkVersionRef, SpanRef, TrackSlot, opening::Interval,
    };

    let packet = input();
    let (_, _, measured) = TopologySpec::measured(&packet, pin()).unwrap();
    let first = measured.intervals()[0];
    for tracks in [None, Some(0), Some(-1), Some(65_536), Some(i64::MAX)] {
        let mut native = first.native.clone();
        native.tracks = tracks;
        let part = Interval {
            native: &native,
            ..first
        };
        let support = SupportInterval::roadbed(native.county_key(), &part, true);
        let rows = account_movements_with_coverage([support], []).unwrap();
        let row = rows[&native.county_key()];
        assert_eq!(row.track_length, Mm::ZERO);
        assert_eq!(row.route_length, Mm::new(2_451_073));
        assert_eq!(row.uncounted_length, row.route_length);
        assert_eq!(row.complete_track_length(), None);
    }

    // Synthetic source-code collisions. Never drop an unknown geography,
    // or group only on local codes across states or countries.
    let mut sources = vec![first.native.clone(); 5];
    sources[0].county_fips = None;
    sources[1].state = None;
    sources[2].country = "CA".into();
    sources[3].county_fips = Some("001".into());
    let supports = sources
        .iter()
        .zip(measured.intervals())
        .map(|(s, part)| SupportInterval::roadbed(s.county_key(), part, true));
    let rows = account_movements_with_coverage(supports, []).unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(
        rows[&sources[0].county_key()].route_length,
        Mm::new(2_451_073)
    );
    assert_eq!(
        rows[&sources[3].county_key()].uncounted_length,
        Mm::new(717_590)
    );

    let other = LinkVersionRef {
        geometry_version: GeometryVersionId::new(ContentHash::hash(b"substituted chainage")),
        ..first.link
    };
    let section = SupportInterval::roadbed(first.native.state_key(), &first, true);
    let wrong = SpanRef::linear(other, first.start, first.end, TrackSlot::Corridor).unwrap();
    assert_eq!(
        account_movements_with_coverage([section], [(wrong, Kg::new(1))]),
        Err(AccountingError::GeometryMismatch {
            expected: first.link,
            found: other
        })
    );
    let circle = SpanRef::circular(
        first.link,
        Mm::new(5),
        Mm::new(2),
        first.end,
        TrackSlot::Corridor,
    )
    .unwrap();
    assert_eq!(
        account_movements_with_coverage([section], [(circle, Kg::new(1))]),
        Err(AccountingError::CircularTraversal(first.link))
    );
    println!("Checked native reporting keys, unusable counts and incompatible spans");
}

#[test]
fn open_lane_only() {
    let mut packet = input();
    let (mut request, mut receipt) = packet.resolve_inputs(pin()).unwrap();
    receipt.taint = Taint::new(Default::default(), true, Default::default());
    packet.receipt = receipt.canonical_bytes();
    assert_eq!(
        TopologySpec::narn(&packet, packet.commitment().unwrap()),
        Err(OpeningFault::Lane)
    );
    for lane in [LicenceLane::ShareAlike, LicenceLane::Private] {
        let mut blocked = input();
        request.lane_ceiling = lane;
        blocked.request = request.canonical_bytes();
        assert_eq!(
            TopologySpec::narn(&blocked, blocked.commitment().unwrap()),
            Err(OpeningFault::Lane)
        );
    }
    println!("Rejected a ShareAlike receipt and both non-Open request ceilings");
}

#[test]
fn inference_requires_the_exact_d0_cut_and_never_qualifies_for_policy() {
    let mut packet = input();
    let (topology, _) = TopologySpec::narn(&packet, pin()).unwrap();
    let mut world = spec(topology);
    assert!(world.digest().is_ok());
    let cut = world.condition_on;
    world.condition_on = frr_core::ids::EvidenceCutId::from_digest(Digest::hash(b"other cut"));
    assert_eq!(
        world.digest(),
        Err(WorldError::IneligibleUse(world.use_case))
    );
    world.condition_on = cut;
    for use_case in [
        WorldUse::BlindedPolicyQualification,
        WorldUse::RoundhouseTraining,
    ] {
        world.use_case = use_case;
        assert_eq!(world.digest(), Err(WorldError::IneligibleUse(use_case)));
    }
    let (_, mut receipt) = packet.resolve_inputs(pin()).unwrap();
    receipt.det = Determinism::D1;
    packet.receipt = receipt.canonical_bytes();
    assert_eq!(
        TopologySpec::narn(&packet, packet.commitment().unwrap()),
        Err(OpeningFault::Scope)
    );
    println!("Mismatched evidence cut, policy use, training use and D1 refused");
}

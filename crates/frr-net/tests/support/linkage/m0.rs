//! BD-0041.6, PO-NET-18. No independent precision audit is claimed.
//! Counts are for the full state extracts, not a sample of successful snaps.
use frr_net::{
    linkage::{Observation, Position, Stratum},
    schema::{
        Jurisdiction, LinkageDenominators,
        LinkedObject::{Bridge, Crossing, Milepost, Yard},
    },
};

use super::super::{T0, release};
use super::{
    ADMITTED_AT, CanonicalTable, Cell, Decision, ExclusionReason, Grant, LinkedObject, NarnSet,
    ProjectionReceipt, READ_SCOPE, Witness, balanced, interpreted, iowa, ledger, record,
};

fn stratum(kind: LinkedObject) -> (&'static LinkageDenominators, &'static Stratum) {
    let mut choices = iowa::baseline().strata().filter(|(d, _)| d.object == kind);
    let row = choices.next().unwrap();
    assert!(choices.next().is_none());
    row
}

#[test]
fn receipt_has_denominators_all_kinds() {
    let linked = iowa::baseline();
    let r = &linked.record().receipt;
    assert_eq!(r.snapshots.len(), 3);
    assert_eq!(r.coverage.source_arc_mm, r.coverage.covered_mm);
    assert_eq!(
        ProjectionReceipt::from_bytes(&r.canonical_bytes()).unwrap(),
        r.clone().into_canonical()
    );
    assert_eq!(
        r.linkage.iter().map(|d| d.object).collect::<Vec<_>>(),
        [Crossing, Milepost, Bridge, Yard]
    );
    for (d, group) in linked.strata() {
        assert!(d.precision.is_none());
        assert_eq!(d.enumerated as usize, group.observations.len());
        let expected = match d.object {
            Crossing => Some((
                frr_ingest::form71::form71_schema().source,
                1_795_956_624_000,
            )),
            Yard => Some((frr_ingest::narn::lines_schema().source, 1_792_540_079_731)),
            Milepost | Bridge => None,
        };
        if let Some((src, edit)) = expected {
            let scope = group.scope.as_ref().unwrap();
            assert_eq!(scope.release.source, src);
            assert_eq!(scope.release.data_edit.unwrap().get(), edit);
            assert!(r.snapshots.contains(&scope.release.snapshot));
            assert_eq!(scope.country, Jurisdiction::Us);
            assert_eq!(scope.state.as_deref(), Some("19"));
            assert_eq!(scope.region.0, "US");
        } else {
            assert!(group.scope.is_none());
            assert_eq!(d.enumerated, 0);
        }
    }
    println!(
        "BD-0041.6 Iowa 4797 arcs, 3868 nodes, 2 sourced frames and 2 unobserved kinds, receipt {}",
        r.digest()
    );
}

#[test]
fn denominator_identities() {
    for (d, g) in iowa::baseline().strata() {
        assert!(balanced(d), "{d:?}");
        let count = |decision| {
            g.observations
                .iter()
                .filter(|r| r.decision == decision)
                .count() as u32
        };
        assert_eq!(d.uniquely_linked, count(Decision::Unique));
        assert_eq!(d.ambiguous, count(Decision::Ambiguous));
        assert_eq!(d.unmatched, count(Decision::Unmatched));
        for &(reason, n) in &d.excluded {
            assert_eq!(n, count(Decision::Excluded(reason)));
        }
        let mut drift = d.clone();
        drift.eligible += 1;
        assert!(!balanced(&drift), "unaccounted eligible row");
        drift = d.clone();
        drift.unmatched += 1;
        assert!(!balanced(&drift), "double counted match");
        drift = d.clone();
        drift.excluded = vec![
            (ExclusionReason::Closed, u32::MAX),
            (ExclusionReason::Sentinel, 1),
        ];
        assert!(!balanced(&drift), "wrapped exclusions");
        drift = d.clone();
        drift.uniquely_linked = u32::MAX;
        drift.ambiguous = 1;
        assert!(!balanced(&drift), "wrapped eligible total");
    }
    println!(
        "BD-0041.6 four measured identities, count drift and both integer overflow paths rejected"
    );
}

fn filings(id: &str) -> Vec<&'static Observation> {
    stratum(Crossing)
        .1
        .observations
        .iter()
        .filter(|r| matches!(&r.witness,Witness::Crossing{number,..} if number==id))
        .collect()
}

#[test]
fn grade_separated_not_linked() {
    // These are actual Form 71 positions. Public/private is not position.
    let rows = filings("966496E");
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows.iter()
            .filter(|r| r.decision == Decision::Excluded(ExclusionReason::DuplicateSourceRow))
            .count(),
        1
    );
    for (id, position) in [
        ("966496E", Position::RailUnder),
        ("307821G", Position::RailOver),
    ] {
        let rows = filings(id);
        let r = rows
            .iter()
            .find(|r| !matches!(r.decision, Decision::Excluded(_)))
            .unwrap();
        assert!(matches!(&r.witness,Witness::Crossing{position:p,..} if *p==position));
        assert!(r.candidates[0].distance.get() < 10_000);
        assert_eq!(r.decision, Decision::Unmatched, "elevated contact at {id}");
        println!(
            "{id} {position:?} at {} mm, preserved without an at-grade link",
            r.candidates[0].distance.get()
        );
    }
    let active = filings("608019B");
    assert_eq!(active.len(), 1);
    assert!(active[0].candidates[0].distance.get() < 5_000);
    assert_eq!(active[0].decision, Decision::Unique);
    let far = filings("966253C");
    assert_eq!(far[0].decision, Decision::Unmatched);
    assert!(
        far[0].candidates.is_empty(),
        "distant coordinate must stay in the state denominator"
    );
}

// Hold one real two-vertex Creston footprint fixed. Three synthetic
// carrier links are either adjacent along its length or close only at
// its centroid. Each has distinct anchor IDs. No invented track is put
// in the statewide receipt.
fn creston_plant(short: bool, shared: bool) -> Observation {
    let (yard, ends) = iowa::creston();
    assert_eq!(yard.paths[0].len(), 2);
    let mut arcs = vec![yard.clone()];
    let mut nodes = ends.to_vec();
    for (i, offset) in [-80, 30, 120].into_iter().enumerate() {
        let mut track = yard.clone();
        track.arc = 800_001 + i as i64;
        track.object_id = track.arc;
        track.net = Some("M".to_owned());
        track.tracks = Some(1);
        track.yard = None;
        track.owner_candidates = vec![if shared {
            "ONE".into()
        } else {
            format!("F{i}")
        }];
        track.trackage_rights.clear();
        let vertices = if short {
            [(357_300, 56_462), (356_930, 56_480)]
        } else {
            [(360_245, 56_289), (353_986, 56_653)]
        };
        track.paths = vec![
            vertices
                .into_iter()
                .map(|(x, y)| [format!("-94.{x:06}"), format!("41.{:06}", y + offset)])
                .collect(),
        ];
        track.from_node = 900_000 + 2 * i as i64;
        track.to_node = track.from_node + 1;
        for (end, template) in ends.iter().enumerate() {
            let mut node = template.clone();
            node.node = track.from_node + end as i64;
            node.object_id = node.node;
            node.point = track.paths[0][end].clone();
            nodes.push(node);
        }
        track.length_mm = Some(
            frr_net::narn::lengths(std::slice::from_ref(&track))
                .unwrap()
                .0[&(track.arc as u32)]
                .get() as i64,
        );
        arcs.push(track);
    }
    let tag = 101 + u8::from(short) * 2 + u8::from(shared);
    let set = NarnSet::with_members(
        (release("SRC-NA-001", tag), CanonicalTable::new(arcs), T0),
        (
            release("SRC-NA-002", tag + 10),
            CanonicalTable::new(nodes),
            T0,
        ),
        false,
        &[READ_SCOPE],
    );
    let grant = Grant(Cell::new(true));
    let linked = interpreted(&set, &grant)
        .linkage(&ledger(vec![]), &record(ADMITTED_AT), None)
        .unwrap();
    let (d, g) = linked.strata().find(|(d, _)| d.object == Yard).unwrap();
    assert_eq!(d.enumerated, 1);
    let observation = &g.observations[0];
    assert_eq!(observation.candidates.len(), 3);
    assert!(
        observation
            .candidates
            .iter()
            .all(|c| c.distance.get() < 30_000)
    );
    let Witness::Yard {
        arc,
        within_twice_mm,
        length,
        service_access,
    } = &observation.witness
    else {
        panic!("missing yard extent")
    };
    assert_eq!(*arc, 346283);
    assert!(length.get() > 500_000);
    assert!(service_access.is_none());
    assert_eq!(*within_twice_mm * 5 < length.get() * 9, short);
    println!(
        "Creston plant, three candidates, shared={shared}, coverage {within_twice_mm}/{} half mm, {:?}",
        length.get() * 2,
        observation.decision
    );
    observation.clone()
}

#[test]
fn yard_centroid_not_linked() {
    assert_eq!(creston_plant(false, false).decision, Decision::Ambiguous);
    assert_eq!(creston_plant(true, true).decision, Decision::Unmatched);
    assert_eq!(creston_plant(false, true).decision, Decision::Unique);
}

#[test]
fn crossing_yard_separate() {
    let (x, xc) = stratum(Crossing);
    let (y, yc) = stratum(Yard);
    assert_ne!(xc.scope, yc.scope);
    assert_eq!((x.enumerated, x.eligible), (15_281, 7_455));
    assert_eq!(
        x.excluded,
        [
            (ExclusionReason::NoGeometry, 5),
            (ExclusionReason::Closed, 7_820),
            (ExclusionReason::DuplicateSourceRow, 1),
        ]
    );
    assert_eq!((y.enumerated, y.eligible), (728, 728));
    assert!(
        xc.observations
            .iter()
            .all(|r| matches!(r.witness, Witness::Crossing { .. }))
    );
    assert!(yc.observations.iter().all(|r| matches!(
        r.witness,
        Witness::Yard {
            service_access: None,
            ..
        }
    )));
    // Captured by the parent battery's artifact step. Precision is absent.
    println!(
        "BD-0041.6 IA projection={} crossing={x:?} yard={y:?}",
        iowa::baseline().record().receipt.digest()
    );
}

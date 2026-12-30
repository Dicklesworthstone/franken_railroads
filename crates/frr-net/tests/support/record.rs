//! BD-0036 cases 10-11. A stable birth identity does not imply stable
//! source footprints, census or custody evidence.
use super::{
    CacheFault, Cell, CoherenceReceiptRef, Grant, Level, LicenceLane, MemberRole, Mm, ProjectFault,
    ProjectionCache, World, hash, ledger, request,
};
use frr_net::schema::SourceMeasureRange;

#[test]
fn cache_tracks_current_measures_and_census_beside_stable_birth_keys() {
    let mut w = World::new();
    let book = ledger(vec![]);
    let grant = Grant(Cell::new(true));
    for level in [Level::Macro, Level::Meso] {
        let mut req = request("US", LicenceLane::Open);
        req.level = level;
        let mut cache = ProjectionCache::default();
        let mut read = |world: &World, warm| {
            let p = world.projector();
            let served = cache.project(&p, &book, &req, &grant).unwrap();
            let (cold, receipt) = p.try_project(&book, &req).unwrap();
            assert_eq!(served.graph, cold);
            assert_eq!(served.receipt, receipt);
            assert_eq!(served.warm, warm);
            served.receipt.coverage
        };
        let before = read(&w, false);
        assert_eq!(before, read(&w, true));
        let carrier = if level == Level::Macro {
            &mut w.macro_carrier
        } else {
            &mut w.carrier
        };
        let old = carrier.root();
        let link = carrier
            .links
            .iter_mut()
            .find(|l| l.arcs.iter().any(|(k, _)| *k == 1))
            .unwrap();
        let index = link.arcs.iter().position(|(k, _)| *k == 1).unwrap();
        let to = link.measures[index].to;
        link.measures[index] = SourceMeasureRange::new(Mm::new(7), to).unwrap();
        assert_eq!(old, carrier.root());
        let gap = read(&w, false);
        assert_eq!(gap.covered_mm + 7, before.covered_mm);
        assert_eq!(gap, read(&w, true));

        let carrier = if level == Level::Macro {
            &mut w.macro_carrier
        } else {
            &mut w.carrier
        };
        carrier
            .census
            .parallel_pairs
            .insert(("US".into(), "M".into()), 4);
        assert_eq!(old, carrier.root());
        let counted = read(&w, false);
        assert_eq!(counted.parallel_pairs, 4);
        assert_eq!(counted, read(&w, true));
        eprintln!(
            "{level:?}: same birth root {old}, seven lost millimetres and new census each invalidated the cached receipt"
        );
    }
}

#[test]
fn warm_projection_never_bypasses_a_lost_member_binding() {
    let mut w = World::new();
    let book = ledger(vec![]);
    let grant = Grant(Cell::new(true));
    let req = request("US", LicenceLane::Open);
    let mut cache = ProjectionCache::default();
    let mut read = |world: &World| cache.project(&world.projector(), &book, &req, &grant);
    let initial = read(&w).unwrap();
    assert!(read(&w).unwrap().warm);
    let original = w.admitted.clone();
    for role in [MemberRole::NarnLines, MemberRole::NarnNodes] {
        w.admitted.members.get_mut(&role).unwrap().snapshot = None;
        assert_eq!(w.admitted.digest(), original.digest());
        assert_eq!(
            read(&w),
            Err(CacheFault::Project(ProjectFault::Unadmitted(role)))
        );
        w.admitted = original.clone();
        assert!(read(&w).unwrap().warm);
    }
    w.admitted.coherence = CoherenceReceiptRef(hash(b"other resolution"));
    let changed = read(&w).unwrap();
    assert!(!changed.warm);
    assert_ne!(changed.receipt.coherence, initial.receipt.coherence);
    assert_eq!(
        changed.receipt,
        w.projector().try_project(&book, &req).unwrap().1
    );
    eprintln!("both missing member snapshots refused after warm read, coherence change rebuilt");
}

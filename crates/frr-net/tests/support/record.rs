//! BD-0036 cases 10-11. A stable birth identity does not imply stable
//! source footprints, census or custody evidence.
use super::{
    CacheFault, Cell, CoherenceReceiptRef, Grant, Level, LicenceLane, MemberRole, Mm, ProjectFault,
    ProjectionCache, World, hash, ledger, request,
};
use frr_net::schema::SourceMeasureRange;

#[test]
fn admitted_cache_cannot_borrow_a_carrier_or_a_lapsed_release() {
    use super::{
        AttrKey, EvidenceClass, Subject, Taint,
        admission::ADMITTED_AT,
        claim,
        parity::{fixture, interpreted, record},
    };
    use frr_net::parity::READ_SCOPE;
    let (set, _) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let mut p = interpreted(&set, &grant);
    let mut req = record(ADMITTED_AT);
    req.attrs.0.insert(AttrKey::new("track_count").unwrap());
    let observed = p.record(&ledger(vec![]), &req).unwrap();
    let site = *observed.facilities.keys().next().unwrap();
    let book = ledger(vec![claim(
        24,
        Subject::Facility(site),
        "track_count",
        EvidenceClass::Reported,
        Taint::default(),
    )]);
    let mut cache = ProjectionCache::default();
    let bare = cache.project(&p.carrier, &book, &req, &grant).unwrap();
    assert_eq!(bare.receipt.counts.claims, 0);
    let admitted = cache.record(&p, &book, &req).unwrap();
    assert!(!admitted.warm);
    assert_eq!(admitted.record.receipt.counts.claims, 1);
    assert_eq!(admitted.record, p.record(&book, &req).unwrap());
    let warm = cache.record(&p, &book, &req).unwrap();
    assert!(warm.warm);
    assert_eq!(warm.record, admitted.record);
    assert_eq!(
        cache
            .project(&p.carrier, &book, &req, &grant)
            .unwrap()
            .receipt,
        bare.receipt
    );
    grant.0.set(false);
    assert_eq!(
        cache.record(&p, &book, &req),
        Err(ProjectFault::AccessDenied)
    );
    grant.0.set(true);
    p.pin.nodes_path = "store/staging/nodes";
    assert_eq!(
        cache.record(&p, &book, &req),
        Err(ProjectFault::UseDenied(MemberRole::NarnNodes))
    );
    p.pin.nodes_path = "open/narn/nodes";
    let empty = frr_src::admission::ReadGate::default();
    p.pin.gate = &empty;
    assert_eq!(
        cache.record(&p, &book, &req),
        Err(ProjectFault::UseDenied(MemberRole::NarnLines))
    );
    p.pin.gate = &set.gate;
    let early = record(ADMITTED_AT - 1);
    assert_eq!(
        cache.record(&p, &book, &early),
        Err(ProjectFault::ReleaseMismatch)
    );
    assert_eq!(cache.record(&p, &book, &req).unwrap(), warm);
    eprintln!(
        "separate site record on the same carrier, renewed principal, cut and both admission reads on retrieval"
    );
}

#[test]
fn loaded_ledger_version_is_not_a_grant_for_different_claims() {
    use super::{BTreeSet, ClaimValue, EvidenceClass, NetValue, Subject, Taint, claim, reported};
    let w = World::new();
    let p = w.projector();
    let open = request("US", LicenceLane::Open);
    let grant = Grant(Cell::new(true));
    let mut cache = ProjectionCache::default();
    let original = reported(&w, 23, 10);
    let mut book = ledger(vec![original.clone()]);
    let version = book.version();
    let first = cache.project(&p, &book, &open, &grant).unwrap();
    assert_eq!(first.receipt.counts.claims, 1);
    assert!(cache.project(&p, &book, &open, &grant).unwrap().warm);

    // A loaded schema Ledger can retain the version and the ID despite
    // changed contents. The cold reader sees the replacement's actual lane.
    let restricted = claim(
        23,
        Subject::Anchor(w.anchor(10)),
        "track_count",
        EvidenceClass::Reported,
        Taint::new(BTreeSet::new(), true, BTreeSet::new()),
    );
    assert_eq!(restricted.id, original.id);
    book.claims_map_mut().insert(original.id, restricted);
    assert_eq!(book.version(), version);
    let cold = p.try_project(&book, &open).unwrap_err();
    assert_eq!(cold.code().raw(), 330);
    assert_eq!(
        cache.project(&p, &book, &open, &grant),
        Err(CacheFault::Project(cold))
    );
    let mut allowed = open.clone();
    allowed.lane_ceiling = LicenceLane::ShareAlike;
    let authorized = cache.project(&p, &book, &allowed, &grant).unwrap();
    assert_eq!(authorized.receipt.taint.lane(), LicenceLane::ShareAlike);

    let mut replacement = original.clone();
    replacement.value = ClaimValue::Exact(NetValue::Mm(42));
    book.claims_map_mut().insert(original.id, replacement);
    let changed = cache.project(&p, &book, &open, &grant).unwrap();
    assert!(!changed.warm);
    assert_ne!(changed.receipt.merkle_root, first.receipt.merkle_root);
    assert_eq!(changed.receipt, p.try_project(&book, &open).unwrap().1);
    assert!(cache.project(&p, &book, &open, &grant).unwrap().warm);
    book.claims_map_mut().remove(&original.id);
    let gone = cache.project(&p, &book, &open, &grant).unwrap();
    assert!(!gone.warm);
    assert_eq!(gone.receipt.counts.claims, 0);
    assert_eq!(gone.receipt.twin_version, version);
    eprintln!(
        "one version, same claim ID: RC-330 for changed lane, new root for changed value, no claim after removal"
    );
}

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

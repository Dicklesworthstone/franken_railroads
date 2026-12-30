//! BD-0036 cases 10-11. A stable birth identity does not imply stable
//! source footprints, census or custody evidence.
use super::{
    CacheFault, Cell, CoherenceReceiptRef, Grant, Level, LicenceLane, MemberRole, Mm, ProjectFault,
    ProjectionCache, World, hash, ledger, request,
};
use frr_net::schema::SourceMeasureRange;

#[test]
fn exact_release_never_certifies_substituted_incidence_or_census() {
    use super::{
        admission::ADMITTED_AT,
        parity::{fixture, interpreted, record},
    };
    use frr_net::{coverage, parity::READ_SCOPE, shards::PageFault};

    let (mut set, _) = fixture(&[READ_SCOPE, coverage::READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let book = ledger(vec![]);
    let mut cache = ProjectionCache::default();
    for level in [Level::Meso, Level::Macro] {
        let mut req = record(ADMITTED_AT);
        req.level = level;
        let p = interpreted(&set, &grant);
        let intact = cache.record(&p, &book, &req).unwrap().record;
        let source = if level == Level::Meso {
            p.carrier.carrier
        } else {
            p.carrier.macro_carrier
        };
        assert!(source.links.len() > 1);
        let mut swapped = source.clone();
        let mut bad_census = source.clone();
        let mut bad_direction = source.clone();
        // Preserve every legitimate ID, interval, endpoint, source claim
        // and total length. Only the edge-to-incidence assignment changes.
        let second = swapped
            .links
            .iter()
            .position(|l| l.shape != swapped.links[0].shape)
            .unwrap();
        let (head, tail) = swapped.links.split_at_mut(second);
        std::mem::swap(&mut head[0].shape, &mut tail[0].shape);
        *bad_census
            .census
            .self_loops
            .entry(("US".into(), "M".into()))
            .or_default() += 1;
        bad_direction.links[0].arcs[0].1 ^= true;
        for changed in [&swapped, &bad_census, &bad_direction] {
            let mut altered = interpreted(&set, &grant);
            if level == Level::Meso {
                altered.carrier.carrier = changed;
                assert_eq!(
                    coverage::project(&altered.carrier, &book, &req, &altered.pin, &[], &[]),
                    Err(coverage::CoverageFault::ReleaseMismatch)
                );
            } else {
                altered.carrier.macro_carrier = changed;
            }
            assert_eq!(
                altered.record(&book, &req),
                Err(ProjectFault::ReleaseMismatch)
            );
            assert_eq!(
                cache.record_page(&altered, &book, &req, None),
                Err(PageFault::Project(ProjectFault::ReleaseMismatch))
            );
        }
        let clean = cache.record(&p, &book, &req).unwrap();
        assert!(clean.warm);
        assert_eq!(clean.record, intact);
    }
    // An omitted interval is diagnosable, but that exception must not
    // authorize a forged edge among the remaining links.
    set.narn.carrier.links.pop().unwrap();
    let req = record(ADMITTED_AT);
    let p = interpreted(&set, &grant);
    let missing = p.record(&book, &req).unwrap();
    assert!(!missing.receipt.conservation.within_tolerance);
    assert!(!missing.receipt.coverage.uncovered.is_empty());
    set.narn.carrier.links[0].arcs[0].1 ^= true;
    assert_eq!(
        interpreted(&set, &grant).record(&book, &req),
        Err(ProjectFault::ReleaseMismatch)
    );
    eprintln!(
        "meso and macro release replay rejected swapped shapes, altered census and reversed segment, including a carrier with a real hole"
    );
}

#[test]
fn released_cut_is_checked_in_the_digitized_frame() {
    use super::{
        admission::ADMITTED_AT,
        parity::{fixture, interpreted, record},
    };
    use frr_net::{
        carrier::{self, Cut},
        narn,
        parity::READ_SCOPE,
        schema::AnchorKind,
    };

    let (set, _) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let book = ledger(vec![]);
    let req = record(ADMITTED_AT);
    let (_, nodes) = narn::sources(&set.lines_rows.rows, &set.nodes_rows.rows).unwrap();
    let arc = set.narn.arcs.iter().find(|a| a.key == 700028).unwrap();
    assert!(arc.from > arc.to);
    let at = arc.length.get() / 3;
    let mut split = carrier::build_cut(
        LicenceLane::Open,
        &set.lines,
        &set.nodes,
        &set.narn.arcs,
        &nodes,
        &[Cut {
            arc: arc.key,
            at: Mm::new(at),
            kind: AnchorKind::LaneEdge,
        }],
    )
    .unwrap();
    let key = (arc.key, arc.length.get() - at);
    let p = |carrier: &carrier::Carrier| {
        let mut p = interpreted(&set, &grant);
        p.carrier.carrier = carrier;
        p.record(&book, &req)
    };
    let validated = p(&split).unwrap();
    assert!(validated.receipt.coverage.uncovered.is_empty());
    assert_eq!(
        validated.receipt.counts.links as usize,
        set.narn.carrier.links.len() + 1
    );
    let cut = split.cuts.remove(&key).unwrap();
    for bad in [at, 0, arc.length.get(), u64::MAX] {
        let mut forged = split.clone();
        forged.cuts.insert((arc.key, bad), cut.clone());
        assert_eq!(p(&forged), Err(ProjectFault::ReleaseMismatch));
    }
    eprintln!(
        "FRAARCID 700028 cut at {at} mirrored to {}, rejected digitized offset and out-of-bounds cuts",
        key.1
    );
}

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

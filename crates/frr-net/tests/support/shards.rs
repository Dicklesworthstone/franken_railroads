//! BD-0036 tests 10 and 11 on the admitted, paged record interface.
use super::{
    AttrKey, BTreeSet, Cell, EvidenceClass, EvidenceCutId, Grant, Ledger, Level, LicenceLane,
    MemberRole, Mm, ProjectFault, ProjectionCache, ProjectionRequest, Provenance, ReadSetRef,
    RecipeRef, Subject, Taint,
    admission::ADMITTED_AT,
    claim, hash, ledger,
    parity::{fixture, interpreted, record},
};
use frr_net::{
    carrier::{self, Cut},
    narn,
    parity::{NarnProjector, READ_SCOPE},
    schema::{AnchorKind, Graph},
    shards::{PageFault, RecordPage},
};
use std::sync::Arc;

/// Reconstruct every page in order and compare against the separate,
/// uncached graph, including all edges at the far side of a page boundary.
fn pages(
    cache: &mut ProjectionCache,
    p: &NarnProjector<'_>,
    book: &Ledger,
    req: &ProjectionRequest,
) -> Vec<RecordPage> {
    let cold = p.record(book, req).unwrap();
    let mut scan = cache.record_pages(p, book, req).unwrap();
    let mut all = Vec::new();
    let mut cursor = None;
    let mut anchors = BTreeSet::new();
    let mut edges = Vec::new();
    loop {
        let page = scan.page(cursor).unwrap();
        assert_eq!(page.receipt, cold.receipt);
        assert_eq!(page.graph_digest, cold.graph.digest());
        assert_eq!(page.shard.graph.level(), req.level);
        let contact = &page.shard.incident;
        assert_eq!(
            contact.keys().copied().collect::<Vec<_>>(),
            page.shard.graph.anchors()
        );
        for (&a, near) in contact {
            let incident: Vec<_> = cold
                .graph
                .edges()
                .iter()
                .filter(|e| e.1 == a || e.2 == a)
                .map(|e| e.0)
                .collect();
            assert_eq!(near.as_ref(), incident);
            anchors.insert(a);
        }
        edges.extend_from_slice(page.shard.graph.edges());
        cursor = page.next;
        all.push(page);
        assert!(all.len() <= 256);
        if cursor.is_none() {
            break;
        }
    }
    assert_eq!(edges, cold.graph.edges());
    let joined = Graph::new(req.level, anchors.into_iter().collect(), edges, vec![]).unwrap();
    assert_eq!(joined.canonical_bytes(), cold.graph.canonical_bytes());
    all
}

#[test]
fn borrowed_scan_rechecks_every_page_and_matches_independent_reads() {
    let (set, _) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let p = interpreted(&set, &grant);
    let req = record(ADMITTED_AT);
    let book = ledger(vec![]);
    let mut cache = ProjectionCache::default();
    let mut stateless = ProjectionCache::default();
    let mut scan = cache.record_pages(&p, &book, &req).unwrap();
    let mut cursor = None;
    let mut count = 0;
    loop {
        grant.0.set(false);
        assert_eq!(
            scan.page(cursor),
            Err(PageFault::Project(ProjectFault::AccessDenied))
        );
        grant.0.set(true);
        let page = scan.page(cursor).unwrap();
        let independent = stateless.record_page(&p, &book, &req, cursor).unwrap();
        assert_eq!(page, independent);
        assert!(!page.reused);
        let retry = scan.page(cursor).unwrap();
        assert!(retry.reused && Arc::ptr_eq(&page.shard, &retry.shard));
        assert_eq!(page.next, retry.next);
        count += 1;
        cursor = page.next;
        if cursor.is_none() {
            break;
        }
        assert!(count < 256);
    }
    assert!(count > 1);
    eprintln!(
        "{count} pages held one input borrow, each refused after revocation and exactly matched a fresh read after renewal"
    );
}

#[test]
fn continuation_rechecks_scope_and_the_exact_parent_projection() {
    let (set, _) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let mut p = interpreted(&set, &grant);
    let req = record(ADMITTED_AT);
    let book = ledger(vec![]);
    let mut cache = ProjectionCache::default();
    let first = pages(&mut cache, &p, &book, &req);
    assert!(first.len() > 1 && first.iter().all(|p| !p.reused));
    let warm = pages(&mut cache, &p, &book, &req);
    for (a, b) in first.iter().zip(&warm) {
        assert!(b.reused && Arc::ptr_eq(&a.shard, &b.shard));
    }
    let next = first[0].next;
    grant.0.set(false);
    assert_eq!(
        cache.record_page(&p, &book, &req, next),
        Err(PageFault::Project(ProjectFault::AccessDenied))
    );
    grant.0.set(true);
    p.pin.nodes_path = "store/staging/nodes";
    assert_eq!(
        cache.record_page(&p, &book, &req, next),
        Err(PageFault::Project(ProjectFault::UseDenied(
            MemberRole::NarnNodes
        )))
    );
    p.pin.nodes_path = "open/narn/nodes";
    assert_eq!(cache.record_page(&p, &book, &req, next).unwrap(), warm[1]);
    let mut other = req.clone();
    other.level = Level::Macro;
    assert_eq!(
        cache.record_page(&p, &book, &other, next),
        Err(PageFault::StaleContinuation)
    );
    pages(&mut cache, &p, &book, &other);
    other.region.0 = "ZZ".into();
    let empty = pages(&mut cache, &p, &book, &other);
    assert_eq!(empty.len(), 1);
    assert!(empty[0].shard.graph.edges().is_empty() && empty[0].next.is_none());
    p.carrier.cut = EvidenceCutId::from_digest(hash(b"different evidence"));
    assert_eq!(
        cache.record_page(&p, &book, &req, next),
        Err(PageFault::StaleContinuation)
    );
    assert!(
        pages(&mut cache, &p, &book, &req)
            .iter()
            .all(|page| !page.reused)
    );
    eprintln!(
        "{} D0 pages, exact graph and contacts, no continuation across revoked access, staging, level or cut",
        first.len()
    );
}

#[test]
fn split_rebuilds_both_sides_of_a_junction_and_reuses_distant_links() {
    let (set, _) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let req = record(ADMITTED_AT);
    let book = ledger(vec![]);
    let mut cache = ProjectionCache::default();
    let old = pages(&mut cache, &interpreted(&set, &grant), &book, &req);
    let boundary = old
        .iter()
        .flat_map(|p| p.shard.incident.values())
        .find(|ids| ids.len() > 1 && ids[0].to_bytes()[0] != ids[1].to_bytes()[0])
        .unwrap();
    let (link, adjacent) = (boundary[0], boundary[1]);
    let source = &set.narn;
    let selected = source.carrier.links.iter().find(|l| l.id == link).unwrap();
    let key = selected.arcs[0].0;
    let arc = source.arcs.iter().find(|a| a.key == key).unwrap();
    let (_, nodes) = narn::sources(&set.lines_rows.rows, &set.nodes_rows.rows).unwrap();
    let split = carrier::build_cut(
        LicenceLane::Open,
        &set.lines,
        &set.nodes,
        &source.arcs,
        &nodes,
        &[Cut {
            arc: key,
            at: Mm::new(arc.length.get() / 2),
            kind: AnchorKind::LaneEdge,
        }],
    )
    .unwrap();
    let mut p = interpreted(&set, &grant);
    p.carrier.carrier = &split;
    assert_eq!(
        cache.record_page(&p, &book, &req, old[0].next),
        Err(PageFault::StaleContinuation)
    );
    let after = pages(&mut cache, &p, &book, &req);
    assert_eq!(
        after[0].receipt.counts.links,
        old[0].receipt.counts.links + 1
    );
    assert!(after[0].receipt.coverage.uncovered.is_empty());
    let touches = |page: &&RecordPage| page.shard.graph.edges().iter().any(|e| e.0 == adjacent);
    let neighbor = after.iter().find(touches).unwrap();
    assert!(!neighbor.reused);
    assert_ne!(
        neighbor.shard.incident,
        old.iter().find(touches).unwrap().shard.incident
    );
    let count = after.iter().filter(|page| page.reused).count();
    assert!(count > 0 && count < after.len());
    for page in &after {
        if page.reused {
            assert!(old.iter().any(|prev| Arc::ptr_eq(&page.shard, &prev.shard)));
        }
    }
    eprintln!(
        "split arc {key} changed the adjacent page at the old junction, reused {count}/{} pages and exactly reconstructed the cold graph",
        after.len()
    );
}

#[test]
fn rights_and_prior_input_changes_invalidate_pages_even_with_fixed_version() {
    let (set, _) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let p = interpreted(&set, &grant);
    let mut req = record(ADMITTED_AT);
    req.attrs.0.insert(AttrKey::new("rights").unwrap());
    let anchor = p.record(&ledger(vec![]), &req).unwrap().graph.anchors()[0];
    let mut rights = claim(
        25,
        Subject::Anchor(anchor),
        "rights",
        EvidenceClass::Reported,
        Taint::default(),
    );
    let mut book = ledger(vec![]);
    let mut cache = ProjectionCache::default();
    let empty = pages(&mut cache, &p, &book, &req);
    let before = book.version();
    // The producer commits its prior in used_inputs. Keep the value, recipe
    // and authority fixed and alter just that read-set reference on round 2.
    let mut previous = empty[0].clone();
    for prior in [b"prior A", b"prior B"] {
        rights.provenance = Provenance::new(
            vec![],
            vec![],
            Some(RecipeRef::from_digest(hash(b"rights recipe"))),
            p.carrier.cut,
            ReadSetRef::from_digest(hash(prior)),
            ReadSetRef::from_digest(hash(b"rights inputs")),
            vec![],
        );
        book.claims_map_mut().insert(rights.id, rights.clone());
        assert_eq!(book.version(), before);
        assert_eq!(
            cache.record_page(&p, &book, &req, previous.next),
            Err(PageFault::StaleContinuation)
        );
        let updated = pages(&mut cache, &p, &book, &req);
        assert!(updated.iter().all(|page| !page.reused));
        assert_ne!(updated[0].receipt.merkle_root, previous.receipt.merkle_root);
        assert_eq!(updated[0].receipt.counts.claims, 1);
        assert!(
            pages(&mut cache, &p, &book, &req)
                .iter()
                .all(|page| page.reused)
        );
        previous = updated.into_iter().next().unwrap();
    }
    eprintln!(
        "same geometry and version, new rights claim then new prior reference, all pages reused only after matching cold rebuild"
    );
}

#[test]
fn cab_cursor_is_canonical_scoped_and_never_a_grant() {
    use frr_core::ids::{PrincipalId, PrincipalKind, PrincipalRef};
    use frr_net::shards::PageAudience;
    let audience = PageAudience {
        principal: PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: hash(b"registry"),
        },
        key: &[133; 32],
    };
    let (set, _) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let p = interpreted(&set, &grant);
    let req = record(ADMITTED_AT);
    let book = ledger(vec![]);
    let mut cache = ProjectionCache::default();
    let all = pages(&mut cache, &p, &book, &req);
    assert!(all.len() > 1);
    let cursor = all[0].next.unwrap().cursor(&audience).to_string();
    {
        let mut scan = cache.record_pages(&p, &book, &req).unwrap();
        for pair in all.windows(2) {
            let token = pair[0].next.unwrap().cursor(&audience).to_string();
            let got = scan.resume(&token, &audience).unwrap();
            assert!(got.reused);
            assert_eq!(got.shard, pair[1].shard);
            assert_eq!(got.next, pair[1].next);
            assert_eq!(got.receipt, pair[1].receipt);
        }
        grant.0.set(false);
        for value in [cursor.as_str(), "bad"] {
            assert_eq!(
                scan.resume(value, &audience),
                Err(PageFault::Project(ProjectFault::AccessDenied))
            );
        }
        grant.0.set(true);
        for other in [
            PageAudience {
                principal: PrincipalRef {
                    id: PrincipalId::new(2),
                    ..audience.principal
                },
                ..audience
            },
            PageAudience {
                principal: PrincipalRef {
                    registry_head: hash(b"new roster"),
                    ..audience.principal
                },
                ..audience
            },
            PageAudience {
                key: &[177; 32],
                ..audience
            },
        ] {
            assert_eq!(
                scan.resume(&cursor, &other),
                Err(PageFault::StaleContinuation)
            );
        }
        let mut changed = cursor.clone();
        let last = changed.pop().unwrap();
        changed.push(if last == '0' { '1' } else { '0' });
        for value in [
            "",
            "非ASCII",
            "00",
            &changed,
            &cursor.to_uppercase(),
            &format!("{cursor}x"),
        ] {
            assert_eq!(
                scan.resume(value, &audience),
                Err(PageFault::StaleContinuation)
            );
        }
    }
    let mut other = req.clone();
    other.level = Level::Macro;
    let mut scan = cache.record_pages(&p, &book, &other).unwrap();
    assert_eq!(
        scan.resume(&cursor, &audience),
        Err(PageFault::StaleContinuation)
    );
    eprintln!(
        "{} shard positions round-trip, reject edits, cross-level and revoked reads",
        all.len() - 1
    );
}

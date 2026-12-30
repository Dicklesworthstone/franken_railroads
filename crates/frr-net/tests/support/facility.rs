//! BD-0036 scope 6. Admission and geographic support precede identity.
use super::{
    AttrKey, Cell, EvidenceClass, Grant, Level, NarnSet, ProjectFault, Projector, Subject, Taint,
    admission::ADMITTED_AT,
    claim, ledger,
    parity::{fixture, interpreted, record},
    release,
};
use frr_ingest::CanonicalTable;
use frr_net::{
    coverage,
    parity::READ_SCOPE,
    schema::{FacilityKind, IdContract, Jurisdiction, NativeKey},
};

#[test]
fn admitted_yards_select_only_their_own_facility_claims() {
    let (mut set, _) = fixture(&[READ_SCOPE, coverage::READ_SCOPE], false);
    let mut req = record(ADMITTED_AT);
    req.attrs.0.insert(AttrKey::new("track_count").unwrap());
    let grant = Grant(Cell::new(true));
    let p = interpreted(&set, &grant);
    let observed = p.record(&ledger(vec![]), &req).unwrap();
    assert_eq!(observed.facilities.len(), 2);
    let mut claims = vec![];
    for (&id, site) in &observed.facilities {
        assert_eq!(site.kind, FacilityKind::Yard);
        assert_eq!(site.source.release, set.lines);
        assert_eq!(site.country, Jurisdiction::Us);
        assert!(!site.provisional);
        assert_eq!(site.contract, IdContract::InternalOnly);
        let tag = match site.name.as_str() {
            "ANCHORAGE" => {
                assert_eq!(site.source.key, NativeKey::FraArc(300024));
                1
            }
            "EAST BROOK YARD" => {
                assert_eq!(site.source.key, NativeKey::FraArc(328175));
                2
            }
            name => panic!("unexpected site {name}"),
        };
        claims.push(claim(
            tag,
            Subject::Facility(id),
            "track_count",
            EvidenceClass::Reported,
            Taint::default(),
        ));
    }
    let book = ledger(claims);
    let (graph, receipt) = Projector::project(&p, &book, &req).unwrap();
    assert_eq!(graph, observed.graph);
    assert_eq!(receipt.counts.claims, 2);
    assert_ne!(receipt.merkle_root, observed.receipt.merkle_root);
    let report = coverage::project(&p.carrier, &book, &req, &p.pin, &[], &[]).unwrap();
    assert_eq!(report.projection, Some(receipt));
    let mut subset = req.clone();
    subset.region.0 = "CA".into();
    assert_eq!(p.record(&book, &subset).unwrap().receipt.counts.claims, 0);
    subset = req.clone();
    subset.level = Level::Macro;
    let macro_view = p.record(&book, &subset).unwrap();
    assert!(macro_view.facilities.is_empty());
    assert_eq!(macro_view.receipt.counts.claims, 0);
    grant.0.set(false);
    assert_eq!(p.record(&book, &req), Err(ProjectFault::AccessDenied));
    grant.0.set(true);
    set.narn
        .carrier
        .links
        .retain(|l| !l.arcs.iter().any(|(k, _)| *k == 300024));
    let missing = interpreted(&set, &grant).record(&book, &req).unwrap();
    assert_eq!(missing.facilities.len(), 1);
    assert_eq!(missing.receipt.counts.claims, 1);
    assert!(!missing.receipt.conservation.within_tolerance);
    eprintln!(
        "two yard witnesses, no orphan station, two claims, zero on macro and one after removing the Anchorage link"
    );
}

#[test]
fn repeated_site_names_stay_source_local_and_mexico_is_provisional() {
    // Fixture admissions over altered records. No claim about the named
    // station or yard existing at these positions in the original release.
    let (base, _) = fixture(&[READ_SCOPE], false);
    let mut arcs = base.lines_rows.rows;
    let mut nodes = base.nodes_rows.rows;
    let mx = arcs.iter_mut().find(|a| a.arc == 900034).unwrap();
    mx.net = Some("Y".into());
    mx.yard = Some("ANCHORAGE".into());
    let ca = nodes.iter_mut().find(|n| n.node == 608056).unwrap();
    ca.passenger_station = Some("ANCHORAGE".into());
    let make = |rev, shuffled| {
        let (mut a, mut n) = (arcs.clone(), nodes.clone());
        if shuffled {
            a.reverse();
            n.reverse();
        }
        NarnSet::with_members(
            (
                release("SRC-NA-001", rev),
                CanonicalTable::new(a),
                ADMITTED_AT - 10,
            ),
            (
                release("SRC-NA-002", 8),
                CanonicalTable::new(n),
                ADMITTED_AT - 9,
            ),
            false,
            &[READ_SCOPE],
        )
    };
    let req = record(ADMITTED_AT);
    let grant = Grant(Cell::new(true));
    let read = |set: NarnSet| {
        interpreted(&set, &grant)
            .record(&ledger(vec![]), &req)
            .unwrap()
    };
    let first = read(make(7, false));
    let reversed = read(make(7, true));
    assert_eq!(first, reversed);
    assert_eq!(first.facilities.len(), 4);
    // D0 extends to the claim commit. Recreate both admissions, then
    // derive the same ordered batch independently from each projection.
    let replay = |shuffled| {
        let set = make(7, shuffled);
        let p = interpreted(&set, &grant);
        let view = p.record(&ledger(vec![]), &req).unwrap();
        let claims = view
            .facilities
            .keys()
            .enumerate()
            .map(|(i, &id)| {
                claim(
                    u8::try_from(i + 1).unwrap(),
                    Subject::Facility(id),
                    "length",
                    EvidenceClass::Reported,
                    Taint::default(),
                )
            })
            .collect();
        let book = ledger(claims);
        let mut query = req.clone();
        query.attrs.0.insert(AttrKey::new("length").unwrap());
        let projected = p.record(&book, &query).unwrap();
        assert_eq!(projected.receipt.counts.claims, 4);
        assert_ne!(projected.receipt.merkle_root, view.receipt.merkle_root);
        (set.narn.carrier.root(), book.version(), projected.receipt)
    };
    assert_eq!(
        replay(false),
        replay(true),
        "D0 carrier, TwinVersion and claim projection"
    );
    let other = read(make(9, true));
    for (&id, site) in &first.facilities {
        assert_eq!(site.contract, IdContract::InternalOnly);
        assert_eq!(site.provisional, site.country == Jurisdiction::Mx);
        if site.kind == FacilityKind::Station {
            assert_eq!(site.source.key, NativeKey::FraNode(608056));
            assert_eq!(site.country, Jurisdiction::Ca);
            assert_eq!(other.facilities.get(&id), Some(site));
        } else {
            assert!(!other.facilities.contains_key(&id));
            assert_eq!(site.source.release, release("SRC-NA-001", 7));
        }
    }
    assert_eq!(
        first
            .facilities
            .values()
            .filter(|s| s.name == "ANCHORAGE")
            .count(),
        3
    );
    assert_eq!(
        first.facilities.values().filter(|s| s.provisional).count(),
        1
    );
    eprintln!(
        "same label on US, CA and MX witnesses stays distinct; reversing input preserves all IDs and only the revised layer changes"
    );
}

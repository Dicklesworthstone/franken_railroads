//! BD-0036 cases 10, 13 and 15 at the snapshot-to-carrier boundary.
use super::{
    Cell, Grant, MemberRole, NarnSet, NetSelection, ProjectFault, ProjectionCache, Taint,
    UtcMillis, ViewMode,
    admission::ADMITTED_AT,
    ledger,
    parity::{interpreted, record},
    structural::structural_for,
};
use frr_ingest::{CanonicalTable, CommittedSnapshots, narn_replay::NarnMirror};
use frr_net::{admitted::NarnReader, parity::READ_SCOPE};
use frr_src::admission::ReadGate;

fn reader(set: &NarnSet) -> NarnReader<'_> {
    NarnReader {
        gate: &set.gate,
        lines_path: "open/narn/lines",
        nodes_path: "open/narn/nodes",
    }
}

#[test]
fn committed_only_carrier_matches_the_issued_record_and_raw_parity() {
    let (set, snapshots) = structural_for(&[READ_SCOPE]);
    let source = reader(&set);
    let grant = Grant(Cell::new(true));
    let req = record(ADMITTED_AT);
    let book = ledger(vec![]);
    let original = interpreted(&set, &grant);
    let cut = original.carrier.cut;
    let loaded = source
        .load(
            &set.manifest,
            &set.receipt,
            &snapshots,
            &grant,
            &req,
            Taint::default(),
        )
        .unwrap();
    let p = loaded.projector(source, &grant, cut, original.carrier.staleness.clone());
    assert!(p.mirror.is_none());
    let cold = p.record(&book, &req).unwrap();
    assert_eq!(cold, original.record(&book, &req).unwrap());
    assert_eq!(cold.receipt.admitted_inputs, set.admitted.digest());
    assert_eq!(cold.receipt.coherence.0, set.receipt.reference().0);
    let mut cache = ProjectionCache::default();
    assert!(!cache.record(&p, &book, &req).unwrap().warm);
    assert!(cache.record(&p, &book, &req).unwrap().warm);
    grant.0.set(false);
    assert_eq!(
        cache.record(&p, &book, &req),
        Err(ProjectFault::AccessDenied)
    );
    grant.0.set(true);
    let empty = ReadGate::default();
    let expired = loaded.projector(
        NarnReader {
            gate: &empty,
            ..source
        },
        &grant,
        cut,
        original.carrier.staleness.clone(),
    );
    assert_eq!(
        cache.record(&expired, &book, &req),
        Err(ProjectFault::UseDenied(MemberRole::NarnLines))
    );
    let mut full = req.clone();
    full.mode = ViewMode::NarnParity(set.lines.clone());
    full.selection = NetSelection::SourceRelease(set.lines.clone());
    assert!(matches!(
        p.replay(&book, &full),
        Err(ProjectFault::ReleaseMismatch)
    ));
    let pair = source
        .load(
            &set.manifest,
            &set.receipt,
            &snapshots,
            &grant,
            &full,
            Taint::default(),
        )
        .unwrap();
    let projector = pair.projector(source, &grant, cut, original.carrier.staleness.clone());
    let parity = projector.replay(&book, &full).unwrap();
    let replay = NarnMirror::read(&snapshots, set.lines.snapshot).unwrap();
    assert_eq!(replay.digest(), parity.feature_root());
    assert_eq!(parity.features().len(), 18);
    assert!(
        parity
            .features()
            .map(|(id, _, bytes)| (id, bytes))
            .eq(replay.features())
    );
    full.selection = NetSelection::SourceRelease(set.nodes.clone());
    assert!(matches!(
        source.load(
            &set.manifest,
            &set.receipt,
            &snapshots,
            &grant,
            &full,
            Taint::default()
        ),
        Err(ProjectFault::ReleaseMismatch)
    ));
    eprintln!(
        "committed fixture: record {} matches A1, parity {} matches 18 raw objects, grant rechecked",
        cold.receipt.digest(),
        replay.digest()
    );
}

#[test]
fn both_uses_and_the_cut_precede_opening_either_member() {
    let (set, _) = structural_for(&[READ_SCOPE]);
    let missing = CommittedSnapshots::default();
    let grant = Grant(Cell::new(false));
    let mut source = reader(&set);
    source.nodes_path = "store/staging/nodes";
    let try_read = |source: NarnReader<'_>, at, taint| {
        source
            .load(
                &set.manifest,
                &set.receipt,
                &missing,
                &grant,
                &record(at),
                taint,
            )
            .err()
            .unwrap()
    };
    assert_eq!(
        try_read(source, ADMITTED_AT, Taint::default()),
        ProjectFault::AccessDenied
    );
    grant.0.set(true);
    assert_eq!(
        try_read(source, ADMITTED_AT, Taint::default()),
        ProjectFault::UseDenied(MemberRole::NarnNodes)
    );
    assert!(matches!(
        try_read(
            source,
            ADMITTED_AT,
            Taint::new(Default::default(), true, Default::default())
        ),
        ProjectFault::Ceiling(_)
    ));
    source.nodes_path = "open/narn/nodes";
    assert_eq!(
        try_read(source, ADMITTED_AT, Taint::default()),
        ProjectFault::ReleaseMismatch
    );
    let (wrong, store) = structural_for(&["net.coverage"]);
    assert!(matches!(
        reader(&wrong).load(
            &wrong.manifest,
            &wrong.receipt,
            &store,
            &grant,
            &record(ADMITTED_AT),
            Taint::default()
        ),
        Err(ProjectFault::UseDenied(MemberRole::NarnLines))
    ));
    assert!(matches!(
        source.load(
            &set.manifest,
            &set.receipt,
            &store,
            &grant,
            &record(ADMITTED_AT - 1),
            Taint::default()
        ),
        Err(ProjectFault::ReleaseMismatch)
    ));
    eprintln!(
        "missing custody cannot mask principal, licence or second-member denial, cutoff excludes future admissions"
    );
}

#[test]
fn freshly_issued_pair_cannot_reinterpret_or_redate_committed_blobs() {
    let (set, store) = structural_for(&[READ_SCOPE]);
    let grant = Grant(Cell::new(true));
    let req = record(ADMITTED_AT);
    let retrieved = set.receipt.lines.retrieved_at_ms;
    let mut reduced = set.manifest.clone();
    reduced.members.remove(&MemberRole::NarnNodes);
    assert!(matches!(
        reader(&set).load(
            &reduced,
            &set.receipt,
            &store,
            &grant,
            &req,
            Taint::default()
        ),
        Err(ProjectFault::ReleaseMismatch)
    ));
    for defect in ["retrieval", "upstream edit", "table"] {
        let mut rows = set.lines_rows.clone();
        let mut release = set.nodes.clone();
        let mut clock = retrieved;
        match defect {
            "retrieval" => clock -= 1,
            "upstream edit" => release.data_edit = Some(UtcMillis::new(1)),
            _ => {
                rows.rows[0].division = Some("new description, same arc".into());
                rows = CanonicalTable::new(rows.rows);
            }
        }
        let other = NarnSet::with_members(
            (set.lines.clone(), rows, clock),
            (release, set.nodes_rows.clone(), retrieved),
            false,
            &[READ_SCOPE],
        );
        assert!(other.receipt.verify());
        assert!(
            matches!(
                reader(&other).load(
                    &other.manifest,
                    &other.receipt,
                    &store,
                    &grant,
                    &req,
                    Taint::default()
                ),
                Err(ProjectFault::ReleaseMismatch)
            ),
            "{defect}"
        );
        eprintln!("refused newly admitted {defect} differing from committed snapshot");
    }
}

//! Exercise the real source cell and Cab cache with test admissions. The
//! publisher bundle is fixture evidence only. No deployment is promoted.
use super::{
    bound::{Cab, RECORD},
    cases::{Grant, pinned, request},
    narn_fixture::NarnSet,
    structural::structural_for,
};
use frr_core::{
    ids::{CellCommitRef, IdemKey},
    lane::Taint,
};
use frr_net::{
    admitted::{NarnReader, NarnSource},
    parity::READ_SCOPE,
    project::ProjectFault,
};
use frr_src::{
    admission::{
        MemberRole::{NarnLines, NarnNodes},
        ReleaseSetManifest,
    },
    release::{DefaultScope, EligibleRelease, advance_head, read_head},
};
use frr_store::memory::MemoryStore;
use serde_json::json;
use std::cell::Cell;

fn reader(set: &NarnSet) -> NarnReader<'_> {
    NarnReader {
        gate: &set.gate,
        lines_path: "open/narn/lines",
        nodes_path: "open/narn/nodes",
    }
}

// Deliberately use the generic store API. The NARN reader must independently
// enforce publisher coherence even if the writer skipped the NARN check.
fn promote(
    db: &mut MemoryStore,
    scope: &DefaultScope,
    set: &NarnSet,
) -> (CellCommitRef, ReleaseSetManifest) {
    let prev = read_head(db, scope).unwrap().state;
    let manifest = set.receipt.manifest(prev.head, prev.roster.version());
    let r = reader(set);
    let members = [
        (NarnLines, r.lines_path, set.lines.snapshot),
        (NarnNodes, r.nodes_path, set.nodes.snapshot),
    ]
    .map(|(role, path, id)| {
        r.gate
            .read_member(path, id, READ_SCOPE, manifest.members[&role])
            .unwrap()
    });
    let release = EligibleRelease::for_default(&manifest, &members).unwrap();
    advance_head(
        db,
        scope,
        release,
        prev.head,
        prev.roster.version(),
        &[],
        IdemKey::from_digest(manifest.id().0),
    )
    .unwrap();
    let head = read_head(db, scope).unwrap();
    assert_eq!(head.state.head, Some(manifest.id()));
    (head.cell_commit, manifest)
}

#[test]
fn structural_head_cannot_supply_a_coherent_default() {
    let (set, snapshots) = structural_for(&[READ_SCOPE]);
    let mut db = MemoryStore::new();
    let scope = DefaultScope("test/narn".into());
    let (commit, manifest) = promote(&mut db, &scope, &set);
    let access = Grant(Cell::new(true));
    let load = |source| {
        reader(&set).load(
            source,
            &set.receipt,
            &snapshots,
            &access,
            &request(),
            Taint::default(),
        )
    };
    load(NarnSource::Explicit(&manifest)).unwrap();
    assert!(matches!(
        load(NarnSource::Promoted {
            store: &db,
            scope: &scope,
            commit,
            manifest: &manifest
        }),
        Err(ProjectFault::ReleaseMismatch)
    ));
    eprintln!("generic head accepted both admissions, structural pair remains explicit only");
}

#[test]
fn reopened_head_and_cab_cursor_bind_the_exact_promotion() {
    let (slice, snapshots) = structural_for(&[READ_SCOPE]);
    let set = NarnSet::with_members(
        (
            slice.lines,
            slice.lines_rows,
            slice.receipt.lines.retrieved_at_ms,
        ),
        (
            slice.nodes,
            slice.nodes_rows,
            slice.receipt.nodes.retrieved_at_ms,
        ),
        true,
        &[READ_SCOPE],
    );
    let mut db = MemoryStore::new();
    let scope = DefaultScope("test/narn".into());
    let genesis = read_head(&db, &scope).unwrap().cell_commit;
    let (a, first) = promote(&mut db, &scope, &set);
    let (b, second) = promote(&mut db, &scope, &set);
    assert_eq!(second.expected_predecessor, Some(first.id()));
    assert_eq!(first.members, second.members);
    assert_ne!(first.id(), second.id());
    let store = db.reopen();
    let access = Grant(Cell::new(true));
    let r = reader(&set);
    let load =
        |reader: NarnReader<'_>, scope: &DefaultScope, commit, manifest: &ReleaseSetManifest| {
            reader.load(
                NarnSource::Promoted {
                    store: &store,
                    scope,
                    commit,
                    manifest,
                },
                &set.receipt,
                &snapshots,
                &access,
                &request(),
                Taint::default(),
            )
        };
    for (commit, manifest) in [(genesis, &first), (b, &first), (a, &second)] {
        assert!(matches!(
            load(r, &scope, commit, manifest),
            Err(ProjectFault::ReleaseMismatch)
        ));
    }
    let other = DefaultScope("test/other".into());
    assert!(matches!(
        load(r, &other, a, &first),
        Err(ProjectFault::ReleaseMismatch)
    ));
    // An inaccessible member must win even over an unknown store coordinate.
    let denied = NarnReader {
        nodes_path: "store/staging/nodes",
        ..r
    };
    assert!(matches!(
        load(denied, &other, a, &first),
        Err(ProjectFault::UseDenied(NarnNodes))
    ));
    access.0.set(false);
    assert!(matches!(
        load(r, &other, a, &first),
        Err(ProjectFault::AccessDenied)
    ));
    access.0.set(true);
    let old = load(r, &scope, a, &first).unwrap();
    let new = load(r, &scope, b, &second).unwrap();
    let pin = pinned(&set, &access);
    let cut = pin.carrier.cut;
    let stale = &pin.carrier.staleness;
    let mut cab = Cab::new(old.projector(r, &access, cut, stale.clone()), snapshots);
    let original = cab.project(RECORD, 0);
    assert_eq!(original["data"]["release_set"], json!(first.id().0));
    assert_eq!(original["data"]["coherence"], "Coherent");
    assert_eq!(original["data"]["length_check"]["arcs"], 18);
    let page = cab.project(&["--level", "meso", "--limit", "1"], 0);
    let cursor = page["page"]["next_cursor"].as_str().unwrap();
    let resume = ["--level", "meso", "--limit", "1", "--cursor", cursor];
    let continuation = cab.project(&resume, 0);
    cab.p = new.projector(r, &access, cut, stale.clone());
    let latest = cab.project(RECORD, 0);
    assert_eq!(latest["data"]["release_set"], json!(second.id().0));
    assert_eq!(original["data"]["members"], latest["data"]["members"]);
    assert_ne!(original["artifact_digest"], latest["artifact_digest"]);
    assert_ne!(
        original["data"]["projection_receipt"]["admitted_inputs"],
        latest["data"]["projection_receipt"]["admitted_inputs"]
    );
    cab.project(&resume, 332);
    cab.p = old.projector(r, &access, cut, stale.clone());
    assert_eq!(cab.project(RECORD, 0), original);
    assert_eq!(cab.project(&resume, 0), continuation);
    access.0.set(false);
    cab.project(&resume, 302);
    eprintln!(
        "two test promotions, identical members, distinct receipts, old pinned cursor resumes only under its original grant and release"
    );
}

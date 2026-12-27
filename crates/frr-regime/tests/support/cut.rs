//! Synthetic Gauge cut for the register tests and the e2e probe. The
//! archived Cab fixture itself is never changed on disk.
use std::collections::BTreeSet;

use frr_claim::{AsOf, CutInputManifest, FixtureEvidence, InformationCut, ReadSetRef, resolve};
use frr_core::{Blake3, ids::AnchorRef, lane::LicenceLane};
use frr_regime::RegisterArchive;

pub fn pin(
    archive: &mut RegisterArchive,
    label: &[u8],
    extra: &[Blake3],
) -> (FixtureEvidence, AnchorRef) {
    assert!(archive.synthetic);
    let mut ev = FixtureEvidence::new();
    let mut members: BTreeSet<_> = archive
        .laws
        .iter()
        .flat_map(|l| &l.sources)
        .chain(archive.actions.iter().flat_map(|a| &a.sources))
        .map(|s| s.digest)
        .collect();
    members.extend(extra.iter().copied());
    let bytes: Vec<_> = members.iter().flat_map(|h| h.to_bytes()).collect();
    let eligible = ReadSetRef::from_digest(Blake3::hash(&bytes));
    let anchor = AnchorRef::from_digest(Blake3::hash(label));
    let time = archive.as_of.start_of_day().unwrap();
    let as_of = AsOf::new(anchor, time, InformationCut::TwinRecord, None);
    ev.insert_anchor(anchor, time);
    ev.insert_read_set(eligible, members.clone());
    ev.insert_cut_manifest(
        anchor,
        time,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible,
            dependencies: vec![],
        },
    );
    let (cut, id) = resolve(&as_of, LicenceLane::Open, None, &ev).unwrap();
    ev.insert_resolved_cut(id, cut, members, time);
    archive.cut = id;
    for card in &mut archive.cards {
        card.cut = id;
    }
    (ev, anchor)
}

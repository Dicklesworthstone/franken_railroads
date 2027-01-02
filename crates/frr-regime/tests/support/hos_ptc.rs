//! Tools shared by the owner-defined examples and tests. This is a
//! synthetic information cut over actual archived regulatory excerpts.
use frr_claim::{
    AsOf, CutInputManifest, FixtureEvidence, InformationCut, ReadSetRef, TimeBound, resolve,
};
use frr_core::{
    Digest,
    ids::{AnchorRef, EvidenceCutId},
    lane::LicenceLane,
};
use frr_regime::{
    us::{UsBook, UsRule, spec::Fixture},
    *,
};
use std::{collections::BTreeSet, fs, path::Path};

pub fn cut(book: &UsBook, extra: &[Digest]) -> (FixtureEvidence, EvidenceCutId) {
    let mut members: BTreeSet<Digest> = UsBook::blobs().into_keys().collect();
    members.extend(extra);
    let bytes = members
        .iter()
        .flat_map(|d| d.to_bytes())
        .collect::<Vec<_>>();
    let set = ReadSetRef::from_digest(Digest::hash(&bytes));
    let at = book.last_retrieval();
    let anchor = AnchorRef::from_digest(Digest::hash(b"BD-0088 synthetic cut"));
    let as_of = AsOf::new(anchor, at, InformationCut::TwinRecord, None);
    let mut e = FixtureEvidence::new();
    e.insert_anchor(anchor, at);
    e.insert_read_set(set, members.clone());
    e.insert_cut_manifest(
        anchor,
        at,
        LicenceLane::Open,
        None,
        CutInputManifest {
            materialized_anchor: anchor,
            eligible: set,
            dependencies: vec![],
        },
    );
    for law in book.rows().laws() {
        if let TimeBound::Unbounded { witness } = law.valid.end() {
            e.insert_unbounded_witness(witness, anchor);
        }
    }
    let (resolved, key) = resolve(&as_of, LicenceLane::Open, None, &e).unwrap();
    e.insert_resolved_cut(key, resolved, members, at);
    (e, key)
}

pub fn foreign(
    book: &UsBook,
    country: Jurisdiction,
    standing: us::Standing,
) -> Result<Register, RowLoadError> {
    let (_, key) = cut(book, &[]);
    let archive = book.archive(key, true);
    let snapshots: Vec<_> = archive
        .snapshots
        .into_iter()
        .map(|p| frr_src::custody::Snapshot::seal(p.manifest))
        .collect();
    let index = SnapshotIndex::from_snapshots(&snapshots);
    let mut law = book.rows().law(UsRule::A2.id()).unwrap().clone();
    law.jurisdiction = country;
    us::load_hos_rows(&index, [(law, standing)])
}

pub fn specs(root: &Path, book: &UsBook) -> Result<(Vec<Fixture>, Digest), String> {
    let mut bytes = b"frr.regime.hos_ptc.v1\0".to_vec();
    let mut cases = Vec::new();
    for dir in ["hos_us", "ptc"] {
        let mut files = fs::read_dir(root.join(dir))
            .map_err(|e| e.to_string())?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        files.sort();
        let start = cases.len();
        for path in files {
            if path.extension().is_none_or(|x| x != "toml") {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let fixture: Fixture =
                toml::from_str(&text).map_err(|e| format!("{} {e}", path.display()))?;
            if path.file_stem().and_then(|s| s.to_str()) != Some(fixture.name())
                || (dir == "hos_us") != matches!(&fixture, Fixture::Hours { .. })
            {
                return Err(format!("wrong name or directory for {}", path.display()));
            }
            fixture
                .validate(book)
                .map_err(|e| format!("{} {e:?}", fixture.name()))?;
            for value in [fixture.name(), text.as_str()] {
                bytes.extend((value.len() as u64).to_be_bytes());
                bytes.extend(value.as_bytes());
            }
            cases.push(fixture);
        }
        if cases.len() - start != 6 {
            return Err(format!("expected six cases under {dir}"));
        }
    }
    Ok((cases, Digest::hash(&bytes)))
}

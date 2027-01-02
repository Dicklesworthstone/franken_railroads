//! A-NET-1 regional cut. Neither snapshot has a publisher joint cut.
//! These are the two original Iowa extracts from the linkage exercise.
//! The expected root comes from the independent six-column IA census.
use super::{CommittedSnapshots, ParseRefusal, Parser, ParserRegistration, Store, commit, refusal};
use crate::{
    excerpts::{EXCERPTS, Layer, NARN_LINES, NARN_NODES, Pins},
    narn::{self, NarnArc, NarnLinesParser, NarnNode, NarnNodesParser},
};
use frr_core::{ContentHash, time::UtcMillis};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Region {
    lines: Pins,
    nodes: Pins,
    carrier_root: ContentHash,
}

pub struct Iowa {
    pub lines: Layer<NarnArc>,
    pub nodes: Layer<NarnNode>,
    pub expected: ContentHash,
}

fn member<P: Parser>(
    store: &dyn Store,
    snapshots: &mut CommittedSnapshots,
    pins: &Pins,
    name: &str,
    parser: P,
) -> Result<Layer<P::Row>, ParseRefusal> {
    let entry = EXCERPTS
        .iter()
        .find(|e| e.parser == name)
        .ok_or_else(|| refusal(None, "missing NARN registration"))?;
    let registration = ParserRegistration {
        source: parser.source(),
        schema: entry.schema()?,
        parser: entry.version()?,
    };
    let sealed = entry.seal(pins)?;
    if sealed.manifest().source != registration.source || registration.parser != parser.version() {
        return Err(refusal(None, "NARN registration mismatch"));
    }
    let snapshot = commit(snapshots, sealed, store, false)?;
    snapshots.read(snapshot, |original, blobs| {
        let table = parser.parse(original, blobs)?;
        registration.verify_output(&parser, &table)?;
        Ok(Layer {
            snapshot,
            edit: pins.arcgis_edit_ms.map(UtcMillis::new),
            table,
        })
    })
}

/// Resolve independently pinned query pages by SnapshotId. The caller
/// builds the Open carrier. No release, permit or admission is minted.
pub fn iowa(store: &dyn Store) -> Result<Iowa, ParseRefusal> {
    let region: Region = serde_json::from_str(include_str!(
        "../../../../../fixtures/net/A-NET-1/iowa-s1.json"
    ))
    .map_err(|_| refusal(None, "invalid Iowa S1 manifest"))?;
    let mut snapshots = CommittedSnapshots::default();
    let lines = member(
        store,
        &mut snapshots,
        &region.lines,
        NARN_LINES,
        NarnLinesParser,
    )?;
    let nodes = member(
        store,
        &mut snapshots,
        &region.nodes,
        NARN_NODES,
        NarnNodesParser,
    )?;
    let integrity = narn::integrity(&lines.table.rows, &nodes.table.rows);
    if integrity.dangling != 0
        || integrity.arcs != 4797
        || nodes.table.rows.len() != 3868
        || lines
            .table
            .rows
            .iter()
            .any(|r| r.state.as_deref() != Some("IA"))
    {
        return Err(refusal(None, "incomplete or out-of-region Iowa S1 layer"));
    }
    Ok(Iowa {
        lines,
        nodes,
        expected: region.carrier_root,
    })
}

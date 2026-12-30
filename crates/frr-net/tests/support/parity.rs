//! BD-0036 case 13. Test admissions over the real, unadmitted Week-0
//! excerpts. The two absent nodes keep this pair Mixed throughout.
use super::{
    AnchorRef, AsOf, AttrKey, BTreeSet, Cell, Grant, InformationCut, LicenceLane, MemberRole,
    NarnSet, NetSelection, ProjectFault, ProjectionRequest, Projector, ReleaseId, Taint, UtcMillis,
    ViewMode, admission::ADMITTED_AT, hash, ledger, request,
};
use frr_ingest::{
    CanonicalTable, excerpts::Excerpts, narn_replay::NarnMirror, narn_set::Coherence,
};
use frr_net::{
    carrier::anchor_id,
    coverage::{self, Failure, NarnParity, ReleasePin, Verdict},
    parity::{NarnProjector, READ_SCOPE},
    schema::{Jurisdiction::Mx, Level},
};

const PAGE: &str = include_str!("../../../../fixtures/ingest/SRC-NA-001/1.0/page-1.json");

pub(super) fn fixture(scopes: &[&str], alter: bool) -> (NarnSet, NarnMirror) {
    let excerpts = Excerpts::load().unwrap();
    let mirror = excerpts.narn_mirror().unwrap();
    let (mut lines, nodes) = excerpts.narn().unwrap();
    if alter {
        // A freshly hashed different interpretation with unchanged geometry,
        // endpoints, NET, country and length would give the same carrier.
        lines.table.rows[0].division = Some("altered".to_string());
        lines.table = CanonicalTable::new(lines.table.rows);
    }
    let l = ReleaseId {
        source: frr_ingest::narn::lines_schema().source,
        snapshot: lines.snapshot,
        published: None,
        data_edit: lines.edit,
    };
    let n = ReleaseId {
        source: frr_ingest::narn::nodes_schema().source,
        snapshot: nodes.snapshot,
        published: None,
        data_edit: nodes.edit,
    };
    let set = NarnSet::with_members(
        (l, lines.table, mirror.manifest().retrieved_at.get()),
        (n, nodes.table, 1_796_018_230_215),
        false,
        scopes,
    );
    (set, mirror)
}

fn pinned<'a>(set: &'a NarnSet, mirror: &'a NarnMirror, access: &'a Grant) -> NarnProjector<'a> {
    NarnProjector {
        mirror: Some(mirror),
        ..interpreted(set, access)
    }
}

pub(super) fn interpreted<'a>(set: &'a NarnSet, access: &'a Grant) -> NarnProjector<'a> {
    NarnProjector {
        carrier: set.projector(),
        mirror: None,
        access,
        pin: ReleasePin {
            gate: &set.gate,
            lines_path: "open/narn/lines",
            nodes_path: "open/narn/nodes",
            manifest: &set.manifest,
            receipt: &set.receipt,
            lines: &set.lines_rows,
            nodes: &set.nodes_rows,
        },
    }
}

pub(super) fn record(at: i64) -> ProjectionRequest {
    let mut r = request("US,MX,CA", LicenceLane::Open);
    r.level = Level::Meso;
    r.attrs.0.clear();
    r.as_of = AsOf::new(
        AnchorRef::from_digest(hash(b"live-anchor")),
        UtcMillis::new(at),
        InformationCut::TwinRecord,
        None,
    );
    r
}

fn exact(set: &NarnSet) -> ProjectionRequest {
    let mut r = record(ADMITTED_AT);
    r.selection = NetSelection::SourceRelease(set.lines.clone());
    r.mode = ViewMode::NarnParity(set.lines.clone());
    r
}

#[test]
fn narn_parity_bit_exact() {
    let (set, mirror) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let p = pinned(&set, &mirror, &grant);
    let req = exact(&set);
    let book = ledger(vec![]);
    assert!(matches!(
        interpreted(&set, &grant).replay(&book, &req),
        Err(ProjectFault::ReleaseMismatch)
    ));
    let view = p.replay(&book, &req).unwrap();
    let graph = view.graph();
    let receipt = view.receipt();
    assert_eq!(graph.edges().len(), 20);
    assert_eq!(graph.anchors().len(), 28);
    assert_eq!(set.narn.carrier.links.len(), 18);
    assert_eq!(receipt.counts.links, 20);
    assert_eq!(receipt.counts.claims, 0);
    assert_eq!(
        receipt.snapshots,
        vec![set.lines.snapshot, set.nodes.snapshot]
    );
    assert_eq!(receipt.coherence, set.admitted.coherence);
    assert!(matches!(set.receipt.coherence, Coherence::Mixed { .. }));
    assert_eq!(receipt.admitted_inputs, set.admitted.digest());
    assert_eq!(receipt.evidence_cut, p.carrier.cut);
    assert_eq!(receipt.coverage.routed_mm, 0);
    assert_eq!(receipt.coverage.source_arc_mm, receipt.coverage.covered_mm);
    assert_eq!(view.feature_root(), mirror.digest());

    // Independent oracle: reassemble the original compact array body with
    // commas. Do not parse and reserialize either side of this comparison.
    let (_, source) = PAGE
        .trim_end()
        .strip_suffix("]}")
        .unwrap()
        .split_once("\"features\":[")
        .unwrap();
    let mut replay = Vec::new();
    let mut links = BTreeSet::new();
    for (arc, link, raw) in view.features() {
        assert!(links.insert(link));
        let row = set.lines_rows.rows.iter().find(|r| r.arc == arc).unwrap();
        let edge = graph.edges().iter().find(|e| e.0 == link).unwrap();
        let endpoint = |id| anchor_id(&set.nodes, u32::try_from(id).unwrap());
        assert_eq!(
            (edge.1, edge.2),
            (endpoint(row.from_node), endpoint(row.to_node))
        );
        let token = std::str::from_utf8(raw).unwrap();
        assert!(token.contains(&format!("\"FRAARCID\":{arc},")));
        assert!(token.contains("\"Shape__Length\":"));
        assert!(token.contains("\"TRKRGHTS9\":"));
        if !replay.is_empty() {
            replay.push(b',');
        }
        replay.extend_from_slice(raw);
    }
    assert_eq!(links.len(), 20);
    assert_eq!(replay, source.as_bytes());
    let (again, second) = Projector::project(&p, &book, &req).unwrap();
    assert_eq!(&again, graph);
    assert_eq!(second.canonical_bytes(), receipt.canonical_bytes());
    eprintln!(
        "20 native arcs, 28 endpoints, {} original bytes, {}. Mixed pair, no turns",
        replay.len(),
        view.feature_root()
    );
}

#[test]
fn parity_passes_coverage_fails() {
    let (mut set, mirror) = fixture(&[READ_SCOPE, coverage::READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let book = ledger(vec![]);
    let req = record(ADMITTED_AT);
    let p = pinned(&set, &mirror, &grant);
    let normal = coverage::project(&p.carrier, &book, &req, &p.pin, &[], &[]).unwrap();
    assert!(
        normal
            .rows
            .values()
            .all(|r| r.parity == NarnParity::Unavailable)
    );
    let (full, exact_full) = p.coverage(&book, &req, &[], &[]).unwrap();
    assert!(full.rows.values().all(|r| r.parity == NarnParity::Pass));
    assert!(full.rows[&Mx].coverage.uncovered.is_empty());
    let root = exact_full.receipt().merkle_root;
    set.narn
        .carrier
        .links
        .retain(|l| !l.arcs.iter().any(|(key, _)| *key == 900034));
    let p = pinned(&set, &mirror, &grant);
    let (report, view) = p.coverage(&book, &req, &[], &[]).unwrap();
    let mx = &report.rows[&Mx];
    assert_eq!(mx.parity, NarnParity::Pass);
    assert!(
        matches!(&mx.verdict, Verdict::Fail { reasons } if reasons.contains(&Failure::Uncovered))
    );
    assert!(mx.coverage.covered_mm < mx.coverage.source_arc_mm);
    assert_eq!(view.features().len(), 20);
    assert_eq!(view.receipt().merkle_root, root);
    assert!(!view.receipt().conservation.within_tolerance);
    assert_eq!(view.receipt().coverage.uncovered.len(), 1);
    eprintln!(
        "MX native 900034 still exact, missing carrier interval {:#?}",
        mx.coverage.uncovered
    );
}

#[test]
fn every_release_read_rechecks_cut_principal_and_use() {
    let (set, mirror) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let book = ledger(vec![]);
    let mut p = pinned(&set, &mirror, &grant);
    let mut req = exact(&set);
    assert!(p.replay(&book, &req).is_ok());
    grant.0.set(false);
    assert_eq!(p.project(&book, &req).unwrap_err().code.raw(), 302);
    grant.0.set(true);
    req.as_of = record(ADMITTED_AT - 1).as_of;
    assert_eq!(p.project(&book, &req).unwrap_err().code.raw(), 250);
    req.as_of = record(ADMITTED_AT).as_of;
    p.pin.nodes_path = "store/staging/nodes";
    assert!(matches!(
        p.replay(&book, &req),
        Err(ProjectFault::UseDenied(MemberRole::NarnNodes))
    ));
    p.carrier.carrier_taint = Taint::new(BTreeSet::new(), true, BTreeSet::new());
    assert_eq!(p.project(&book, &req).unwrap_err().code.raw(), 330);
    let (other, mirror) = fixture(&[coverage::READ_SCOPE], false);
    let q = pinned(&other, &mirror, &grant);
    assert_eq!(q.project(&book, &req).unwrap_err().code.raw(), 306);
    assert!(matches!(
        q.coverage(&book, &record(ADMITTED_AT), &[], &[]),
        Err(coverage::CoverageFault::Projection(
            ProjectFault::UseDenied(MemberRole::NarnLines)
        ))
    ));
    eprintln!(
        "refused revoked principal, pre-admission cut, staging, ShareAlike and coverage-only grant"
    );
}

#[test]
fn release_selection_and_interpretation_must_match_in_full() {
    let (mut set, mirror) = fixture(&[READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let book = ledger(vec![]);
    let req = exact(&set);
    let mut sibling = set.lines.clone();
    sibling.data_edit = None;
    let mut wrong = req.clone();
    wrong.mode = ViewMode::NarnParity(sibling.clone());
    let mut other = req.clone();
    other.selection = NetSelection::SourceRelease(sibling);
    let mut partial = req.clone();
    partial.region.0 = "US".into();
    let mut fields = req.clone();
    fields.attrs.0.insert(AttrKey::new("track_count").unwrap());
    let mut macro_level = req.clone();
    macro_level.level = Level::Macro;
    for (invalid, rc) in [
        (wrong, 250),
        (other, 250),
        (partial, 620),
        (fields, 620),
        (macro_level, 620),
    ] {
        let p = pinned(&set, &mirror, &grant);
        assert_eq!(p.project(&book, &invalid).unwrap_err().code.raw(), rc);
    }
    set.lines_rows.rows[0].division = None;
    assert_eq!(
        pinned(&set, &mirror, &grant)
            .project(&book, &req)
            .unwrap_err()
            .code
            .raw(),
        250
    );
    let (other, mirror) = fixture(&[READ_SCOPE], true);
    assert_eq!(other.narn.carrier.root(), set.narn.carrier.root());
    assert!(other.lines_rows.verify());
    assert_ne!(other.lines_rows.digest, mirror.table());
    assert_eq!(
        pinned(&other, &mirror, &grant)
            .project(&book, &req)
            .unwrap_err()
            .code
            .raw(),
        250
    );
    eprintln!("same carrier rejected for stale or rehashed DIVISION and mismatched selectors");
}

#[test]
fn a_second_admission_on_the_same_bytes_cannot_shadow_or_replace_a_member() {
    use super::{ProjectionCache, admission};
    use frr_ingest::{Interpretation, Parser, narn};
    use frr_src::admission::ReadGate;

    let (mut set, mirror) = fixture(&[READ_SCOPE, coverage::READ_SCOPE], false);
    let grant = Grant(Cell::new(true));
    let book = ledger(vec![]);
    let req = record(ADMITTED_AT);
    let expected = pinned(&set, &mirror, &grant).record(&book, &req).unwrap();
    let members = [
        (
            MemberRole::NarnLines,
            Interpretation {
                snapshot: set.lines.snapshot,
                parser: narn::NarnLinesParser.version(),
                schema: narn::lines_schema(),
                canonical: set.lines_rows.digest,
            },
        ),
        (
            MemberRole::NarnNodes,
            Interpretation {
                snapshot: set.nodes.snapshot,
                parser: narn::NarnNodesParser.version(),
                schema: narn::nodes_schema(),
                canonical: set.nodes_rows.digest,
            },
        ),
    ];
    let mut cache = ProjectionCache::default();
    for reversed in [false, true] {
        for omit in [
            None,
            Some(MemberRole::NarnLines),
            Some(MemberRole::NarnNodes),
        ] {
            let mut gate = ReadGate::default();
            for (role, interp) in &members {
                // Both uses are authorized on the same interpretation. Only
                // one of the two receipts belongs to the release manifest.
                let exact = admission::scoped(
                    interp.id(),
                    interp.snapshot,
                    &[READ_SCOPE, coverage::READ_SCOPE],
                );
                let sibling = admission::scoped(
                    interp.id(),
                    interp.snapshot,
                    &[READ_SCOPE, coverage::READ_SCOPE, "net.replay"],
                );
                assert_eq!(exact.id(), set.manifest.members[role]);
                assert_ne!(sibling.id(), exact.id());
                let mut grants = [sibling, exact];
                if reversed {
                    grants.reverse();
                }
                for receipt in grants {
                    if omit != Some(*role) || receipt.id() != set.manifest.members[role] {
                        gate.add(receipt, interp.clone());
                    }
                }
            }
            set.gate = gate;
            let p = pinned(&set, &mirror, &grant);
            let result = cache.record(&p, &book, &req);
            if let Some(missing) = omit {
                assert_eq!(result, Err(ProjectFault::UseDenied(missing)));
                assert!(
                    matches!(p.replay(&book, &exact(&set)), Err(ProjectFault::UseDenied(role)) if role == missing)
                );
                assert!(matches!(p.coverage(&book, &req, &[], &[]),
                    Err(coverage::CoverageFault::Read(role, _)) if role == missing));
            } else {
                let got = result.unwrap();
                assert_eq!(got.warm, reversed);
                assert_eq!(got.record, expected);
                let (report, replay) = p.coverage(&book, &req, &[], &[]).unwrap();
                assert_eq!(
                    report.projection.unwrap().admitted_inputs,
                    expected.receipt.admitted_inputs
                );
                assert_eq!(
                    replay.receipt().admitted_inputs,
                    expected.receipt.admitted_inputs
                );
            }
        }
    }
    eprintln!(
        "both admission orders, two distinct real grants per interpretation, either pinned member absent on warm retrieval"
    );
}

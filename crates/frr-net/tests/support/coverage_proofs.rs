//! BD-0041.2 cases 6–9. Exercise interval unions separately from the
//! source feature replay. The excerpts are local test admissions only.
use super::{
    arc, build, carrier, hash, lines,
    narn_fixture::{NarnSet, lines_table, resolving},
    triangle,
};
use frr_claim::{AsOf, InformationCut};
use frr_core::{ids::AnchorRef, lane::LicenceLane, quantity::Mm, time::UtcMillis};
use frr_ingest::{CanonicalTable, TableDigest, excerpts::Excerpts};
use frr_net::{
    cache::{Access, Denied},
    coverage::{self, CoverageFault, Failure, NarnParity, ReleasePin, Verdict},
    parity::{self, NarnProjector},
    schema::{
        AttrSet, CarrierCoverage, Determinism, Jurisdiction::Us, Ledger, Level, NetSelection,
        ProjectionRequest, Region, ReleaseId, SchemaError, SpanRef, TrackSlot, ViewMode,
    },
};

struct Grant;
impl Access for Grant {
    fn authorize(&self, _: &ProjectionRequest) -> Result<(), Denied> {
        Ok(())
    }
}

fn request() -> ProjectionRequest {
    ProjectionRequest {
        level: Level::Meso,
        mode: ViewMode::Record,
        as_of: AsOf::new(
            AnchorRef::from_digest(hash(b"fixture-read")),
            UtcMillis::new(super::admission::ADMITTED_AT),
            InformationCut::TwinRecord,
            None,
        ),
        region: Region("US,CA,MX".into()),
        attrs: AttrSet(Default::default()),
        det: Determinism::D0,
        lane_ceiling: LicenceLane::Open,
        selection: NetSelection::AsKnown,
    }
}
fn pin(set: &NarnSet) -> ReleasePin<'_> {
    ReleasePin {
        gate: &set.gate,
        lines_path: "open/narn/lines",
        nodes_path: "open/narn/nodes",
        manifest: &set.manifest,
        receipt: &set.receipt,
        lines: &set.lines_rows,
        nodes: &set.nodes_rows,
    }
}
fn ledger() -> Ledger {
    Ledger::empty(hash(b"fixture-origin"))
}

#[test]
fn coverage_receipt_check() {
    let set = NarnSet::new(resolving(lines_table()), true);
    let (req, book) = (request(), ledger());
    let report = coverage::project(&set.projector(), &book, &req, &pin(&set), &[], &[]).unwrap();
    let row = &report.rows[&Us];
    let receipt = report.projection.as_ref().unwrap();
    let total = set
        .lines_rows
        .rows
        .iter()
        .filter(|a| a.country == "US")
        .map(|a| u64::try_from(a.length_mm.unwrap()).unwrap())
        .sum::<u64>();
    assert_eq!((row.lengths.arcs, total), (15, 24_522_211));
    assert_eq!(row.verdict, Verdict::Pass);
    assert_eq!(row.parity, NarnParity::Unavailable);
    assert_eq!(row.coverage.source_arc_mm, total);
    assert_eq!(row.coverage.covered_mm, total);
    assert!(row.coverage.uncovered.is_empty() && row.coverage.overlaps.is_empty());
    assert_eq!(
        receipt.coverage.covered_mm,
        report
            .rows
            .values()
            .map(|v| v.coverage.covered_mm)
            .sum::<u64>()
    );
    assert_eq!(receipt.coverage.source_arc_mm, receipt.coverage.covered_mm);
    assert_eq!(receipt.admitted_inputs, set.admitted.digest());
    assert_eq!(receipt.coherence, set.admitted.coherence);
    assert_eq!(receipt.evidence_cut, set.projector().cut);
    eprintln!(
        "test admissions US {total}/{total} mm, table={} receipt={}",
        set.lines_rows.digest.0,
        hash(&receipt.canonical_bytes())
    );
}

fn two_equal(positions: &[(u32, u64, u64)]) -> CarrierCoverage {
    let mut arcs = [arc(1, 1, 2), arc(2, 2, 3)];
    for a in &mut arcs {
        a.length = Mm::new(1000);
    }
    let c = build(&arcs, &[]);
    carrier::coverage(&lines(), &arcs, positions, &c.census).unwrap()
}

#[test]
fn mutant_dup_plus_omission() {
    let parts = [(1, 0, 1000), (1, 0, 1000)];
    let c = two_equal(&parts);
    assert_eq!(
        parts.iter().map(|(_, a, b)| b - a).sum::<u64>(),
        c.source_arc_mm
    );
    assert_eq!((c.source_arc_mm, c.covered_mm), (2000, 1000));
    assert_eq!((c.uncovered.len(), c.overlaps.len()), (1, 1));
    assert_eq!(c.uncovered[0].1.length().get(), 1000);
    assert_eq!(c.overlaps[0].2, 2);
    assert_ne!(c.uncovered[0].0, c.overlaps[0].0);
    eprintln!("equal scalar totals, real coverage {c:?}");
}

#[test]
fn mutant_sum_not_union() {
    let parts = [(1, 0, 1000), (2, 0, 221), (2, 220, 999)];
    let c = two_equal(&parts);
    assert_eq!(
        c.covered_mm, 1999,
        "one duplicated mm cannot hide one missing mm"
    );
    assert_eq!(c.uncovered[0].1.from.get(), 999);
    assert_eq!(c.overlaps[0].1.from.get(), 220);
    assert_eq!(c.overlaps[0].1.to.get(), 221);
    assert_eq!(c.overlaps[0].2, 2);
    let positive = two_equal(&[(1, 0, 1000), (2, 0, 220), (2, 220, 1000)]);
    assert_eq!(positive.covered_mm, 2000);
    assert!(positive.uncovered.is_empty() && positive.overlaps.is_empty());
    eprintln!("duplicate and lost interval {c:?}, touching control {positive:?}");
}

#[test]
fn merge_parallel_is_rejected_even_with_complete_coverage() {
    use frr_net::schema::{
        AnchorKind, LinkBirthKey, LinkIdRegistry, LinkShape, NativeKey, Orientation, SourceKey,
    };
    let set = parallel_rows();
    let mut c = set.narn.carrier.clone();
    let check = |carrier: &carrier::Carrier| {
        let mut p = set.projector();
        p.carrier = carrier;
        coverage::project(&p, &ledger(), &request(), &pin(&set), &[], &[])
    };
    let normal = check(&c).unwrap();
    assert_eq!(c.links.len(), 2);
    assert_eq!(c.census.parallel_total(), 1);
    let at = carrier::anchor_id(&set.nodes, 312341);
    // Plant the rejected pre-normalization walk. Both source intervals
    // are visited once, but the separate tracks are welded into a ring.
    let mut merged = c.links[0].clone();
    let other = &c.links[1];
    merged.arcs = vec![(300006, true), (304977, false)];
    merged.measures.push(other.measures[0]);
    merged.shape = LinkShape::Closed {
        at,
        orientation: Orientation::Canonical,
    };
    let sources = merged
        .arcs
        .iter()
        .zip(&merged.measures)
        .map(|(&(key, _), &m)| {
            (
                SourceKey {
                    release: set.lines.clone(),
                    key: NativeKey::FraArc(key),
                },
                m,
            )
        })
        .collect();
    merged.birth =
        LinkBirthKey::from_sources(LicenceLane::Open, None, set.lines.clone(), at, at, sources)
            .unwrap();
    c.registry = LinkIdRegistry::default();
    merged.id = c.registry.mint(&merged.birth).unwrap();
    c.links = vec![merged];
    c.anchors =
        std::collections::BTreeMap::from([(312341, (at, AnchorKind::ClosedRepresentative))]);
    let total = carrier::coverage(
        &set.lines,
        &set.narn.arcs,
        &c.footprints(&set.narn.arcs),
        &c.census,
    )
    .unwrap();
    assert_eq!(total, normal.projection.unwrap().coverage);
    assert_eq!(check(&c), Err(CoverageFault::ReleaseMismatch));
    eprintln!(
        "merge_parallel accounted for all {} mm but lost topology",
        total.covered_mm
    );
}

fn parallel_rows() -> NarnSet {
    let rows = lines_table()
        .rows
        .into_iter()
        .filter(|r| matches!(r.arc, 300006 | 304977))
        .collect();
    NarnSet::new(CanonicalTable::new(rows), true)
}

#[test]
fn mutant_arc_reversal() {
    let mut set = parallel_rows();
    let before = set.narn.carrier.root();
    let first = &mut set.narn.carrier.links[0].arcs[0].1;
    *first = !*first;
    assert_eq!(set.narn.carrier.root(), before);
    // The orientation bit belongs to this materialization. A source
    // reversal with no corresponding carrier rebuild is inconsistent.
    assert_eq!(
        coverage::project(
            &set.projector(),
            &ledger(),
            &request(),
            &pin(&set),
            &[],
            &[]
        ),
        Err(CoverageFault::ReleaseMismatch)
    );
    let mut arcs = triangle("baseline_edges");
    for i in 0..2 {
        let c = build(&arcs, &[]);
        let t = TableDigest(hash(&[i]));
        let (v, period) = carrier::link_version(&c.links[0], t).unwrap();
        let span = SpanRef::circular(v, Mm::new(2003), Mm::new(2017), period, TrackSlot::Corridor)
            .unwrap();
        let projected = c.span_footprints(&arcs, t, &[span]).unwrap();
        // The traversal goes V2->V0, but source measures run V0->V2.
        assert_eq!(projected, [(3, 989, 1003)]);
        assert_ne!(projected, [(3, 0, 14)]);
        let r = carrier::coverage(&lines(), &arcs, &projected, &c.census).unwrap();
        assert_eq!(r.covered_mm, 14);
        assert_eq!(r.uncovered.last().unwrap().1.to.get(), 989);
        eprintln!("digitization {i}, 14 mm over the final source {projected:?}");
        super::reverse(&mut arcs[2], &mut []);
    }
}

#[test]
fn mutant_seam_loop_span() {
    let arcs = triangle("baseline_edges");
    let c = build(&arcs, &[]);
    let table = TableDigest(hash(b"triangle"));
    let (v, period) = carrier::link_version(&c.links[0], table).unwrap();
    assert_eq!(period.get(), 3006);
    let span =
        |x, y| SpanRef::circular(v, Mm::new(x), Mm::new(y), period, TrackSlot::Corridor).unwrap();
    let seam = span(2989, 25);
    let complement = span(25, 2989);
    let first = c.span_footprints(&arcs, table, &[seam]).unwrap();
    assert_eq!(first, [(3, 0, 17), (1, 0, 25)]);
    let count = |spans: &[SpanRef]| {
        let pieces = c.span_footprints(&arcs, table, spans).unwrap();
        carrier::coverage(&lines(), &arcs, &pieces, &c.census).unwrap()
    };
    let full = count(&[seam, complement]);
    assert_eq!(full.covered_mm, 3006);
    assert!(full.uncovered.is_empty() && full.overlaps.is_empty());
    let lost = count(&[span(0, 25), complement]);
    assert_eq!(lost.covered_mm, 3006 - 17);
    assert_eq!(lost.uncovered.len(), 1);
    // Replacing the wrap by its sorted endpoints doubles its complement.
    let doubled = count(&[complement, complement]);
    assert_eq!(doubled.covered_mm, 3006 - 42);
    assert_eq!(doubled.uncovered.len(), 2);
    assert_eq!(doubled.overlaps.len(), 3);
    let wrong = SpanRef::linear(v, Mm::ZERO, period, TrackSlot::Corridor).unwrap();
    assert_eq!(
        c.span_footprints(&arcs, table, &[wrong]),
        Err(SchemaError::InconsistentGeometry(v.link))
    );
    eprintln!("seam {first:?}, clipped missing 17 mm, doubled complement missing 42 mm");
}

#[test]
fn mutant_same_id_geometry_revision() {
    // Remove an interior station in the test table. Neither endpoint,
    // the source identity, nor MILES changes. The payload does change.
    let prior = parallel_rows();
    let mut rows = prior.lines_rows.rows.clone();
    let alignment = rows.iter_mut().find(|r| r.arc == 304977).unwrap();
    assert!(alignment.paths[0].len() > 2);
    alignment.paths[0].remove(1);
    let changed = NarnSet::new(CanonicalTable::new(rows), true);
    let arcs = &prior.narn.arcs;
    let c = &prior.narn.carrier;
    let table = prior.lines_rows.digest;
    let revised = changed.lines_rows.digest;
    assert_ne!(table, revised);
    assert_eq!(c, &changed.narn.carrier);
    let link = c.links.iter().find(|l| l.arcs[0].0 == 304977).unwrap();
    let (old, len) = carrier::link_version(link, table).unwrap();
    let (new, _) = carrier::link_version(link, revised).unwrap();
    assert_eq!(old.link, new.link);
    assert_ne!(old.geometry_version, new.geometry_version);
    let span = SpanRef::linear(old, Mm::new(401), len, TrackSlot::Corridor).unwrap();
    let bytes = span.canonical_bytes();
    let before = c.span_footprints(arcs, table, &[span]).unwrap();
    assert_eq!(
        changed
            .narn
            .carrier
            .span_footprints(&changed.narn.arcs, revised, &[span]),
        Err(SchemaError::InconsistentGeometry(new.link))
    );
    assert_eq!(span.canonical_bytes(), bytes);
    assert_eq!(c.span_footprints(arcs, table, &[span]).unwrap(), before);
    let mut stale = pin(&prior);
    stale.lines = &changed.lines_rows;
    assert_eq!(
        coverage::project(&prior.projector(), &ledger(), &request(), &stale, &[], &[]),
        Err(CoverageFault::ReleaseMismatch)
    );
    eprintln!(
        "reused ID {:?}, historical support {before:?} only on {:?}",
        old.link, old.geometry_version
    );
}

// Keep the raw 20 rows, including the two missing endpoint records. A
// Mixed pair can exercise source parity but cannot become a default head.
#[test]
fn parity_passes_coverage_fails() {
    let excerpts = Excerpts::load().unwrap();
    let mirror = excerpts.narn_mirror().unwrap();
    let (ln, nd) = excerpts.narn().unwrap();
    let mut set = NarnSet::with_members(
        (
            ReleaseId {
                source: frr_ingest::narn::lines_schema().source,
                snapshot: ln.snapshot,
                published: None,
                data_edit: ln.edit,
            },
            ln.table,
            mirror.manifest().retrieved_at.get(),
        ),
        (
            ReleaseId {
                source: frr_ingest::narn::nodes_schema().source,
                snapshot: nd.snapshot,
                published: None,
                data_edit: nd.edit,
            },
            nd.table,
            1_796_018_230_215,
        ),
        false,
        &[parity::READ_SCOPE, coverage::READ_SCOPE],
    );
    let measure = |s: &NarnSet| {
        let p = NarnProjector {
            carrier: s.projector(),
            pin: pin(s),
            mirror: Some(&mirror),
            access: &Grant,
        };
        let (report, view) = p.coverage(&ledger(), &request(), &[], &[]).unwrap();
        let raw: Vec<_> = view.features().map(|(k, _, b)| (k, b.to_vec())).collect();
        assert_eq!(raw.len(), 20);
        assert_eq!(report.rows[&Us].parity, NarnParity::Pass);
        (report, raw, view.feature_root())
    };
    let (before, features, root) = measure(&set);
    let full = &before.rows[&Us].coverage;
    assert_eq!(full.covered_mm, full.source_arc_mm);
    let k = 300_024;
    let lost = set.narn.arcs.iter().find(|a| a.key == k).unwrap().length;
    let n = set.narn.carrier.links.len();
    set.narn
        .carrier
        .links
        .retain(|link| !link.arcs.iter().any(|(a, _)| *a == k));
    assert_eq!(set.narn.carrier.links.len() + 1, n);
    let (after, raw, again) = measure(&set);
    assert_eq!(again, root);
    assert_eq!(raw, features);
    let us = &after.rows[&Us];
    assert!(matches!(&us.verdict,Verdict::Fail{reasons} if reasons.contains(&Failure::Uncovered)));
    assert_eq!(full.source_arc_mm - us.coverage.covered_mm, lost.get());
    assert_eq!(us.coverage.uncovered.len(), 1);
    assert_eq!(us.coverage.uncovered[0].1.length(), lost);
    let receipt = after.projection.unwrap();
    assert!(!receipt.conservation.within_tolerance);
    assert_eq!(receipt.conservation.unexplained_mm, lost.get());
    eprintln!(
        "US missing {k}, {} mm lost, 20 identical native rows root={root}",
        lost.get()
    );
}

#[test]
fn iowa_partition_recovers_every_source_interval() {
    // This CSV is an independently extracted US subset. Its digest
    // identifies a test frame and confers no admission or US-wide proof.
    const IOWA: &str = include_str!("../../../../fixtures/net/A-NET-1/iowa.csv");
    let table = TableDigest(hash(IOWA.as_bytes()));
    let arcs: Vec<_> = IOWA
        .lines()
        .skip(1)
        .map(|line| {
            let fields: Vec<_> = line.split(',').collect();
            assert_eq!(fields.len(), 6);
            assert_eq!(fields[4], "US");
            carrier::SourceArc {
                key: fields[0].parse().unwrap(),
                from: fields[1].parse().unwrap(),
                to: fields[2].parse().unwrap(),
                length: Mm::new(fields[3].parse().unwrap()),
                country: fields[4].into(),
                net: (!fields[5].is_empty()).then(|| fields[5].to_owned()),
                vertices: Vec::new(),
            }
        })
        .collect();
    let c = build(&arcs, &[]);
    assert_eq!(arcs.len(), 4797);
    assert_eq!(c.census.self_loop_total(), 2);
    assert_eq!(c.census.parallel_total(), 483);
    let mut spans = Vec::new();
    for link in &c.links {
        let (v, len) = carrier::link_version(link, table).unwrap();
        let at = Mm::new(len.get() / 3);
        assert_ne!(at, Mm::ZERO);
        let part = |a, b| match link.shape {
            super::LinkShape::Open { .. } => SpanRef::linear(v, a, b, TrackSlot::Corridor).unwrap(),
            super::LinkShape::Closed { .. } => {
                SpanRef::circular(v, a, b, len, TrackSlot::Corridor).unwrap()
            }
        };
        spans.push(part(Mm::ZERO, at));
        spans.push(part(
            at,
            if matches!(link.shape, super::LinkShape::Closed { .. }) {
                Mm::ZERO
            } else {
                len
            },
        ));
    }
    let measure = |selection: &[SpanRef]| {
        let projected = c.span_footprints(&arcs, table, selection).unwrap();
        carrier::coverage(&lines(), &arcs, &projected, &c.census).unwrap()
    };
    let full = measure(&spans);
    assert_eq!(
        (full.source_arc_mm, full.covered_mm),
        (8_321_359_325, 8_321_359_325)
    );
    assert!(full.uncovered.is_empty() && full.overlaps.is_empty());
    spans.reverse();
    assert_eq!(measure(&spans), full);
    let missing = spans.pop().unwrap();
    let gap = measure(&spans);
    assert_eq!(full.covered_mm - gap.covered_mm, missing.length().get());
    assert!(!gap.uncovered.is_empty());
    assert!(gap.overlaps.is_empty());
    eprintln!(
        "Iowa fixture={} root={} links={} covered={} lost={}",
        table.0,
        c.root(),
        c.links.len(),
        full.covered_mm,
        missing.length().get()
    );
}

#[test]
fn unrepresentable_total_is_never_a_complete_receipt() {
    let mut rows = [arc(1, 2, 3), arc(2, 3, 4)];
    rows[0].length = Mm::new(u64::MAX);
    let c = build(&rows, &[]);
    let full = c.footprints(&rows);
    assert_eq!(
        carrier::coverage(&lines(), &rows, &full, &c.census),
        Err(SchemaError::InvalidMeasure)
    );
    assert!(carrier::link_version(&c.links[0], TableDigest(hash(b"overflow"))).is_none());
    eprintln!("rejected aggregate and link length exceeding u64");
}

//! BD-0039. Analytic carrier fixtures. Admission, coherence and the real
//! projector path are exercised in project.rs with the committed NARN data.
use frr_core::{
    key::{Sha256, SnapshotId},
    lane::{LicenceLane, SrcId},
    quantity::Mm,
};
use frr_net::{
    carrier::{self, Carrier, SourceArc},
    coverage::{
        Attribution, Captured, CoverageDisposition, CoverageFault, CoverageReport, Failure,
        NET_CLASSES, NarnParity, ParentArc, RespondentState, Scope, Verdict,
    },
    schema::{
        Footprint,
        Jurisdiction::{Ca, Mx, Us},
        MatchQuality, NativeKey, ReleaseId, SourceKey, SourceMeasureRange,
    },
};
use std::collections::BTreeMap;

fn release(source: &str, n: u8) -> ReleaseId {
    ReleaseId {
        source: SrcId::new(source).unwrap(),
        snapshot: SnapshotId(Sha256([n; 32])),
        published: None,
        data_edit: None,
    }
}
fn arc(key: u32, c: &str, net: &str) -> SourceArc {
    SourceArc {
        key,
        from: key * 2,
        to: key * 2 + 1,
        length: Mm::new(10_000),
        country: c.into(),
        net: Some(net.into()),
        vertices: vec![],
    }
}
fn span(a: u64, b: u64) -> SourceMeasureRange {
    SourceMeasureRange::new(Mm::new(a), Mm::new(b)).unwrap()
}

struct Fixture {
    lines: ReleaseId,
    nodes: ReleaseId,
    arcs: Vec<SourceArc>,
    carrier: Carrier,
    lengths: BTreeMap<u32, Mm>,
}
impl Fixture {
    fn new(arcs: Vec<SourceArc>) -> Self {
        let lines = release("SRC-NA-001", 1);
        let nodes = release("SRC-NA-002", 2);
        let carrier = carrier::build(LicenceLane::Open, &lines, &nodes, &arcs, &[]).unwrap();
        let lengths = arcs.iter().map(|a| (a.key, a.length)).collect();
        Self {
            lines,
            nodes,
            arcs,
            carrier,
            lengths,
        }
    }
    fn three() -> Self {
        Self::new(vec![
            arc(1, "US", "M"),
            arc(2, "CA", "S"),
            arc(3, "MX", "Y"),
            arc(4, "CA", "S"),
        ])
    }
    fn key(&self, k: u32) -> SourceKey {
        SourceKey {
            release: self.lines.clone(),
            key: NativeKey::FraArc(k),
        }
    }
    fn link(&mut self, k: u32) -> &mut carrier::CarrierLink {
        self.carrier
            .links
            .iter_mut()
            .find(|l| l.arcs[0].0 == k)
            .unwrap()
    }
    fn drop_link(&mut self, k: u32) {
        self.carrier.links.retain(|l| l.arcs[0].0 != k);
    }
    fn capture(&self) -> Captured<'_> {
        Captured {
            lines: &self.lines,
            nodes: &self.nodes,
            arcs: &self.arcs,
            carrier: &self.carrier,
            geodesic: &self.lengths,
        }
    }
    fn report(&self) -> CoverageReport {
        self.capture().observe(&[], &[]).unwrap()
    }
}

#[test]
fn union_not_sum_mutant() {
    let mut f = Fixture::three();
    // Two distinct links now land on the same source. The sum is unchanged.
    f.link(4).arcs[0].0 = 2;
    let r = f.report();
    let row = &r.rows[&Ca];
    let c = &row.coverage;
    eprintln!("CA duplication and omission: {c:?}");
    assert_eq!((c.source_arc_mm, c.covered_mm), (20_000, 10_000));
    assert_eq!(c.uncovered, [(f.key(4), span(0, 10_000))]);
    assert_eq!(c.overlaps, [(f.key(2), span(0, 10_000), 2)]);
    assert_eq!(
        row.verdict,
        Verdict::Fail {
            reasons: vec![Failure::Uncovered]
        }
    );
}

#[test]
fn parity_passes_coverage_fails() {
    // Independent of the projector's release replay, parse the
    // pinned raw NARN page and compare every complete canonical row with
    // the separately committed row bytes. Remove only the MX projection.
    use frr_ingest::narn;
    use frr_src::custody::CanonicalRow;
    macro_rules! raw {
        ($name:literal) => {
            include_bytes!(concat!("../../../fixtures/ingest/SRC-NA-001/1.0/", $name))
        };
    }
    let lines = narn::lines(
        raw!("layer.json"),
        raw!("ids.json"),
        &[raw!("page-1.json").to_vec()],
    )
    .unwrap();
    let expected: Vec<_> = std::str::from_utf8(raw!("expected_rows.jsonl"))
        .unwrap()
        .lines()
        .map(|s| frr_core::ContentHash::hash(s.as_bytes()))
        .collect();
    // The page follows OBJECTID. The independent row fixture uses the
    // canonical key (FRAARCID) order, just like the ingest digest.
    let mut ordered: Vec<_> = lines.rows.iter().collect();
    ordered.sort_by_cached_key(|row| row.key());
    let actual: Vec<_> = ordered.into_iter().map(CanonicalRow::row_hash).collect();
    assert_eq!(actual.len(), 20);
    assert_eq!(actual, expected, "NARN canonical row bytes changed");
    let (arcs, _) = frr_net::narn::sources(&lines.rows, &[]).unwrap();
    let mut f = Fixture::new(arcs);
    f.carrier
        .links
        .retain(|link| !link.arcs.iter().any(|p| p.0 == 900034));
    let mut r = f.report();
    let row = r.rows.get_mut(&Mx).unwrap();
    assert_eq!(row.parity, NarnParity::Unavailable);
    row.parity = if expected == actual {
        NarnParity::Pass
    } else {
        NarnParity::Fail
    };
    eprintln!(
        "fixture parity {:?}, projected gaps {:?}",
        row.parity, row.coverage.uncovered
    );
    assert_eq!(row.parity, NarnParity::Pass);
    assert_eq!(row.coverage.uncovered, [(f.key(900034), span(0, 439_296))]);
    assert_eq!(
        row.coverage_verdict(),
        Verdict::Fail {
            reasons: vec![Failure::Uncovered]
        }
    );
    assert_eq!(row.verdict, row.coverage_verdict());
}

#[test]
fn fallback_ca_fail() {
    for (key, missing, peer) in [(2, Ca, Mx), (3, Mx, Ca)] {
        let mut f = Fixture::three();
        assert_eq!(f.report().coverage_scope, Scope::All);
        f.drop_link(key);
        let r = f.report();
        eprintln!(
            "dropped {missing:?} => {:?} {:?}",
            r.coverage_scope, r.rows[&missing].disposition
        );
        assert_eq!(r.coverage_scope, Scope::UsOnly);
        assert_eq!(r.rows[&Us].disposition, CoverageDisposition::Included);
        assert_eq!(
            r.rows[&missing].disposition,
            CoverageDisposition::Omitted {
                country: missing,
                reasons: vec![Failure::Uncovered],
                fallback: Scope::UsOnly
            }
        );
        assert_eq!(r.rows[&peer].verdict, Verdict::Pass);
        assert_eq!(
            r.rows[&peer].disposition,
            CoverageDisposition::Omitted {
                country: peer,
                reasons: vec![Failure::PeerFailed(missing)],
                fallback: Scope::UsOnly
            }
        );
    }
}

#[test]
fn us_fail_blocks() {
    let mut f = Fixture::three();
    f.drop_link(1);
    for _ in 0..2 {
        let r = f.report();
        eprintln!(
            "US gap => {:?}, {:?}",
            r.coverage_scope, r.rows[&Us].disposition
        );
        assert_eq!(r.coverage_scope, Scope::Blocked);
        assert_eq!(r.rows[&Us].disposition, CoverageDisposition::Blocking);
        assert_eq!(
            r.rows[&Us].verdict,
            Verdict::Fail {
                reasons: vec![Failure::Uncovered]
            }
        );
        f.drop_link(3);
    }
}

#[test]
fn zero_length_link_detected() {
    let mut f = Fixture::three();
    f.link(3).measures[0] = SourceMeasureRange {
        from: Mm::new(7),
        to: Mm::new(7),
    };
    let r = f.report();
    eprintln!("MX degenerate link => {:?}", r.rows[&Mx].verdict);
    assert_eq!(r.rows[&Us].zero_length_links, 0);
    assert_eq!(r.rows[&Mx].zero_length_links, 1);
    assert!(
        matches!(&r.rows[&Mx].verdict,Verdict::Fail{reasons} if reasons.contains(&Failure::ZeroLengthLink))
    );
}

#[test]
fn geodesic_miles_threshold() {
    for (n, bad, pass) in [
        (250, 3, false),
        (250, 2, true),
        (100, 1, true),
        (99, 1, false),
    ] {
        let mut f = Fixture::new((1..=n).map(|id| arc(id, "US", "M")).collect());
        for (&id, mm) in &mut f.lengths {
            // Exactly 0.5% is within tolerance. Exercise both signs.
            let delta = if id <= bad { 51 } else { 50 };
            *mm = Mm::new(if id % 2 == 0 {
                10_000 + delta
            } else {
                10_000 - delta
            });
        }
        let r = f.report();
        let us = &r.rows[&Us];
        eprintln!("geodesic {:?} => {:?}", us.lengths, us.verdict);
        assert_eq!(
            (us.lengths.arcs, us.lengths.over),
            (u64::from(n), u64::from(bad))
        );
        assert_eq!(us.verdict == Verdict::Pass, pass);
        assert_eq!(
            r.rows[&Ca].verdict,
            Verdict::Fail {
                reasons: vec![Failure::NoSourceArcs]
            }
        );
    }
}

#[test]
fn by_parent_accounting() {
    let mut f = Fixture::three();
    let id = f.link(2).id;
    let key = SourceKey {
        release: release("SRC-CA-001", 3),
        key: NativeKey::NrwnNid([5; 16]),
    };
    let footprint = |a, b| {
        (
            id,
            Footprint::new(
                key.clone(),
                span(a, b),
                Mm::new(a),
                Mm::new(b),
                false,
                MatchQuality::Exact,
            )
            .unwrap(),
        )
    };
    let mut parent = ParentArc {
        key: key.clone(),
        country: Ca,
        net: "S".into(),
        length: Mm::new(10_000),
        footprints: vec![footprint(0, 7_000), footprint(3_000, 9_000)],
    };
    let report = f
        .capture()
        .observe(std::slice::from_ref(&parent), &[])
        .unwrap();
    let ca = &report.rows[&Ca];
    eprintln!(
        "same geometry, distinct native keys: {:?}",
        ca.coverage.by_parent
    );
    assert_eq!(
        ca.coverage.by_parent,
        BTreeMap::from([
            (f.lines.source.clone(), (20_000, 20_000)),
            (key.release.source.clone(), (10_000, 9_000))
        ])
    );
    assert_eq!(ca.by_net["S"].by_parent, ca.coverage.by_parent);
    assert_eq!(ca.coverage.source_arc_mm, 20_000);
    assert_eq!(
        ca.coverage.routed_mm, 0,
        "the meso coverage graph has no routing projection"
    );
    parent.footprints[0].0 = f.link(3).id;
    assert_eq!(
        f.capture().observe(&[parent], &[]),
        Err(CoverageFault::InvalidParent)
    );
}

#[test]
fn parent_support_stops_at_the_country_seam() {
    // One unmarked, degree-two chain CA CA US CA. A Canadian parent
    // cannot land in the middle US section, even with Canadian ends.
    let key = SourceKey {
        release: release("SRC-CA-001", 3),
        key: NativeKey::NrwnNid([5; 16]),
    };
    let mut arcs: Vec<_> = ["CA", "CA", "US", "CA"]
        .into_iter()
        .zip(1..)
        .map(|(c, k)| SourceArc {
            from: k,
            to: k + 1,
            ..arc(k, c, "M")
        })
        .collect();
    let mut root = None;
    for reversed in [false, true] {
        let f = Fixture::new(arcs.clone());
        assert_eq!(f.carrier.links.len(), 1);
        let link = &f.carrier.links[0];
        assert_eq!(
            root.get_or_insert_with(|| f.carrier.root()),
            &f.carrier.root()
        );
        let land = |lo, hi| {
            // The carrier can run either way. Express the test positions
            // along the original chain and keep NRWN distances separate.
            let (s0, s1) = if link.arcs[0].0 == 1 {
                (lo, hi)
            } else {
                (40_000 - hi, 40_000 - lo)
            };
            let fp = Footprint::new(
                key.clone(),
                span(0, 7_500),
                Mm::new(s0),
                Mm::new(s1),
                reversed,
                MatchQuality::Exact,
            )
            .unwrap();
            let parent = ParentArc {
                key: key.clone(),
                country: Ca,
                net: "M".into(),
                length: Mm::new(9_000),
                footprints: vec![(link.id, fp)],
            };
            f.capture().observe(&[parent], &[])
        };
        for (lo, hi) in [(0, 20_000), (30_000, 40_000)] {
            let report = land(lo, hi).unwrap();
            assert_eq!(
                report.rows[&Ca].coverage.by_parent[&key.release.source],
                (9_000, 7_500)
            );
            assert_eq!(report.rows[&Us].coverage.source_arc_mm, 10_000);
        }
        for (lo, hi) in [
            (20_000, 30_000),
            (10_000, 20_001),
            (29_999, 35_000),
            (0, 40_000),
        ] {
            assert_eq!(
                land(lo, hi).err(),
                Some(CoverageFault::InvalidParent),
                "Canadian support crossed the US section at [{lo}, {hi}), reversed={reversed}"
            );
        }
        eprintln!(
            "{}: NRWN spans stop at the US boundaries, reversed={reversed}",
            f.carrier.root()
        );
        for a in &mut arcs {
            std::mem::swap(&mut a.from, &mut a.to);
        }
        arcs.reverse();
    }
}

#[test]
fn net_class_breakdown_sums() {
    let mut arcs: Vec<_> = NET_CLASSES
        .iter()
        .enumerate()
        .map(|(i, c)| arc(i as u32 + 1, "US", c))
        .collect();
    // A self-loop, a parallel pair and an anchorless cycle. F and a null
    // class must both contribute to the single Unconfirmed bin.
    arcs[0].to = arcs[0].from;
    arcs[0].vertices = vec![[1, 1], [2, 2], [1, 1]];
    arcs[1].net = Some("F".into());
    arcs[9].net = None;
    let mut parallel = arc(11, "US", "Y");
    parallel.from = arcs[2].from;
    parallel.to = arcs[2].to;
    arcs.push(parallel);
    for k in 12..=14 {
        let mut a = arc(k, "US", "S");
        a.from = k + 100;
        a.to = if k == 14 { 112 } else { k + 101 };
        arcs.push(a);
    }
    let r = Fixture::new(arcs.clone()).report();
    let us = &r.rows[&Us];
    eprintln!("NET totals and closed census: {:?}", us.coverage);
    assert_eq!(us.by_net.len(), 10);
    for code in NET_CLASSES {
        assert!(us.by_net[code].source_arc_mm > 0, "missing {code}");
    }
    assert_eq!(us.by_net["Unconfirmed"].covered_mm, 20_000);
    assert_eq!(us.by_net["M"].self_loops, 1);
    assert_eq!(us.by_net["S"].closed_components, 1);
    assert_eq!(us.by_net["Y"].parallel_pairs, 1);
    assert_eq!(
        us.by_net.values().map(|b| b.source_arc_mm).sum::<u64>(),
        140_000
    );
    assert_eq!(
        us.by_net.values().map(|b| b.covered_mm).sum::<u64>(),
        us.coverage.covered_mm
    );
    assert_eq!(us.coverage.covered_mm, 140_000);
    arcs.reverse();
    assert_eq!(
        r,
        Fixture::new(arcs).report(),
        "permutation changed the report"
    );
}

#[test]
fn residual_table_per_respondent_state() {
    let mut f = Fixture::three();
    f.link(1).measures[0] = span(0, 4_000);
    let key = f.key(1);
    let who = |name: &str, state: &str| RespondentState {
        respondent: name.into(),
        state: state.into(),
    };
    let a = |to, a, b, unavailable| Attribution {
        to,
        key: key.clone(),
        range: span(a, b),
        unavailable,
    };
    let mut assignments = vec![
        a(who("A", "OR"), 2_000, 8_000, false),
        a(who("A", "OR"), 7_000, 9_000, false),
        a(who("A", "OR"), 1_000, 5_000, true),
        a(who("A", "WA"), 0, 1_000, false),
        a(who("B", "OR"), 9_000, 10_000, false),
    ];
    let report = f.capture().observe(&[], &assignments).unwrap();
    let residuals = &report.residuals;
    eprintln!("uncovered or unavailable by respondent and state: {residuals:?}");
    assert_eq!(residuals.len(), 3);
    assert_eq!(
        residuals[&who("A", "OR")].intervals,
        [(key, span(1_000, 9_000))]
    );
    assert_eq!(residuals[&who("A", "OR")].unavailable_mm, 8_000);
    assert_eq!(residuals[&who("A", "WA")].unavailable_mm, 0);
    assert_eq!(residuals[&who("B", "OR")].unavailable_mm, 1_000);
    assignments.reverse();
    assert_eq!(report, f.capture().observe(&[], &assignments).unwrap());
    assignments[0].key.release.snapshot = f.nodes.snapshot;
    assert_eq!(
        f.capture().observe(&[], &assignments),
        Err(CoverageFault::InvalidAttribution)
    );
}

#[test]
fn malformed_footprints_are_not_silently_zipped_or_clipped() {
    let mut f = Fixture::three();
    let id = f.link(1).id;
    let check = |f: &Fixture| {
        assert_eq!(
            f.capture().observe(&[], &[]),
            Err(CoverageFault::InvalidMeasures(id))
        )
    };
    f.link(1).measures[0] = span(1, 10_001);
    check(&f);
    f.link(1).measures.clear();
    check(&f);
    eprintln!("rejected out-of-range and missing measures on {id:?}");
}

#[path = "support/admission.rs"]
mod admission;
#[path = "support/narn.rs"]
mod narn_fixture;

use frr_claim::{AsOf, InformationCut};
use frr_core::{ContentHash, ids::AnchorRef, time::UtcMillis};
use frr_net::{
    coverage::{self, Ceiling, ReleasePin},
    schema::{
        AttrSet, Determinism, Ledger, Level, NetSelection, ProjectionRequest, Region, ViewMode,
    },
};
use narn_fixture::{NarnSet, lines_table, resolving};

const T0: i64 = 1_767_225_600_000;
const DAY: i64 = 86_400_000;
fn hash(label: &[u8]) -> ContentHash {
    ContentHash::hash(label)
}
fn request() -> ProjectionRequest {
    ProjectionRequest {
        level: Level::Meso,
        mode: ViewMode::Record,
        as_of: AsOf::new(
            AnchorRef::from_digest(hash(b"live-anchor")),
            UtcMillis::new(admission::ADMITTED_AT),
            InformationCut::TwinRecord,
            None,
        ),
        selection: NetSelection::AsKnown,
        region: Region("US,CA,MX".into()),
        attrs: AttrSet(Default::default()),
        lane_ceiling: LicenceLane::Open,
        det: Determinism::D0,
    }
}

fn pin(set: &NarnSet) -> ReleasePin<'_> {
    ReleasePin {
        gate: &set.gate,
        lines_path: "fixtures/ingest/SRC-NA-001/1.0/page-1.json",
        nodes_path: "fixtures/ingest/SRC-NA-002/1.0/page-1.json",
        manifest: &set.manifest,
        receipt: &set.receipt,
        lines: &set.lines_rows,
        nodes: &set.nodes_rows,
    }
}

fn run(set: &NarnSet, req: &ProjectionRequest) -> Result<CoverageReport, CoverageFault> {
    let pin = pin(set);
    let ledger = Ledger::empty(hash(b"ledger-genesis"));
    coverage::project(&set.projector(), &ledger, req, &pin, &[], &[])
}

#[test]
fn exact_member_admission_cut_precedes_coverage() {
    let set = NarnSet::new(resolving(lines_table()), true);
    let mut req = request();
    assert!(run(&set, &req).is_ok());
    req.as_of = AsOf::new(
        req.as_of.anchor(),
        UtcMillis::new(admission::ADMITTED_AT - 1),
        InformationCut::TwinRecord,
        None,
    );
    assert_eq!(run(&set, &req), Err(CoverageFault::ReleaseMismatch));
    eprintln!("coverage accepts the admission instant and refuses the preceding millisecond");
}

#[test]
fn row_per_country() {
    let set = NarnSet::new(resolving(lines_table()), true);
    let report = run(&set, &request()).unwrap();
    let receipt = report.projection.as_ref().unwrap();
    assert_eq!(report.rows.len(), 3);
    assert_eq!(report.coverage_scope, Scope::All);
    let mut total = 0;
    for (c, arcs, mm) in [(Us, 15, 24_522_211), (Ca, 2, 86_429), (Mx, 1, 439_296)] {
        let r = &report.rows[&c];
        let support = r.support.as_ref().unwrap();
        eprintln!(
            "{c:?}: {arcs} arcs, {:?}, {:?}, {:?}",
            r.coverage, support.ceiling, r.verdict
        );
        assert_eq!(support.manifest, set.manifest);
        assert_eq!(support.admitted, set.admitted);
        assert_eq!(support.use_scope, "net.coverage");
        assert_eq!(support.coherence, set.receipt.coherence);
        assert_eq!(support.ceiling, Ceiling::Coherent);
        assert_eq!(receipt.admitted_inputs, support.admitted.digest());
        assert_eq!(receipt.coherence, support.admitted.coherence);
        assert_eq!(r.lines, set.lines);
        assert_eq!(r.nodes, set.nodes);
        assert_eq!(r.provisional_identity, c == Mx);
        assert_eq!(r.lengths.arcs, arcs);
        assert_eq!(r.parity, NarnParity::Unavailable);
        assert_eq!(r.verdict, Verdict::Pass);
        assert_eq!((r.coverage.source_arc_mm, r.coverage.covered_mm), (mm, mm));
        total += mm;
    }
    assert_eq!(total, receipt.coverage.covered_mm);
    assert_eq!(total, 25_047_936);
    let mut req = request();
    req.region = Region("MX,US,CA".into());
    assert_eq!(report.rows, run(&set, &req).unwrap().rows);
}

#[test]
fn structural_only_ceiling_recorded() {
    let set = NarnSet::new(resolving(lines_table()), false);
    let report = run(&set, &request()).unwrap();
    for row in report.rows.values() {
        assert_eq!(row.support.as_ref().unwrap().ceiling, Ceiling::M0ExactPin);
        assert_eq!(row.verdict, Verdict::Pass);
        assert_eq!(row.parity, NarnParity::Unavailable);
    }
    let mixed = NarnSet::new(lines_table(), false);
    for row in run(&mixed, &request()).unwrap().rows.values() {
        assert_eq!(row.support.as_ref().unwrap().ceiling, Ceiling::Mixed);
        assert!(
            matches!(&row.verdict,Verdict::Fail{reasons} if reasons.contains(&Failure::MixedRelease))
        );
    }
    eprintln!("StructuralOnly certifies captured intervals only, Mixed keeps its failed rows");
}

#[test]
fn release_bindings_and_scope_are_checked_before_use() {
    let mut set = NarnSet::new(resolving(lines_table()), false);
    let mut req = request();
    req.level = Level::Macro;
    assert_eq!(run(&set, &req), Err(CoverageFault::UnsupportedProjection));
    req = request();
    req.region = Region("US,US,CA".into());
    assert_eq!(run(&set, &req), Err(CoverageFault::UnsupportedProjection));
    req = request();
    set.lines_rows.rows[0].country = "MX".into();
    assert_eq!(run(&set, &req), Err(CoverageFault::ReleaseMismatch));
    set.lines_rows = resolving(lines_table());
    set.narn.arcs[0].country = "CA".into();
    assert_eq!(run(&set, &req), Err(CoverageFault::ReleaseMismatch));
    set.narn.arcs[0].country = set.lines_rows.rows[0].country.clone();
    assert!(run(&set, &req).is_ok());
    let original = set.admitted.clone();
    set.admitted
        .members
        .get_mut(&frr_src::admission::MemberRole::NarnLines)
        .unwrap()
        .interpretation =
        frr_src::custody::InterpretationId(hash(b"alternate interpretation of the same snapshot"));
    assert_eq!(run(&set, &req), Err(CoverageFault::ReleaseMismatch));
    set.admitted = original;
    set.manifest.expected_roster = frr_src::admission::ReaderRosterVersion(hash(b"wrong roster"));
    assert_eq!(run(&set, &req), Err(CoverageFault::ReleaseMismatch));
    eprintln!(
        "macro scope, duplicate country, stale table, changed carrier inventory and changed roster refused"
    );
}

#[test]
fn country_projection_checks_authority_before_reading_either_table() {
    use frr_ingest::{Interpretation, Parser, narn};
    use frr_src::admission::{MemberRole, ReadGate, ReadRefusal};
    let mut set = NarnSet::new(resolving(lines_table()), false);
    let mut staged = pin(&set);
    staged.nodes_path = "store/staging/nodes";
    let ledger = Ledger::empty(hash(b"ledger-genesis"));
    assert_eq!(
        coverage::project(&set.projector(), &ledger, &request(), &staged, &[], &[]),
        Err(CoverageFault::Read(
            MemberRole::NarnNodes,
            ReadRefusal::Staging
        ))
    );
    // A perfectly valid receipt on the very same bytes authorizes a different consumer.
    let interp = Interpretation {
        snapshot: set.lines.snapshot,
        parser: narn::NarnLinesParser.version(),
        schema: narn::lines_schema(),
        canonical: set.lines_rows.digest,
    };
    set.gate = ReadGate::default();
    set.gate.add(
        admission::real(interp.id(), interp.snapshot, "other"),
        interp,
    );
    set.lines_rows.rows[0].country = "MX".into();
    assert!(
        matches!(run(&set,&request()),Err(CoverageFault::Read(MemberRole::NarnLines,
        ReadRefusal::NoAdmission{use_scope,..})) if use_scope=="net.coverage")
    );
    eprintln!("staging and wrong-use admissions refused before stale table validation");
}

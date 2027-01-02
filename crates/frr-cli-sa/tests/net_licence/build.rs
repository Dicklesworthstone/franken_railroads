//! Test admissions over the complete Week-0 excerpts. The two missing
//! endpoints stay Mixed. All three production projections here emit D0.
//! A future floating-point projector needs its own D1 comparison.
use super::{admission::ADMITTED_AT, hash, narn_fixture::NarnSet};
use frr_claim::{
    Additivity, AggregateRef, AsOf, ClaimValue, EvidenceClass, EvidenceColour, IdentificationRef,
    InformationCut, KnowledgeState, PeriodRef, PopulationRef, Provenance, ReadSetRef, RecipeRef,
    SpatialSupport, Support, TimeBound, ValidWindow,
};
use frr_core::{
    ids::{AnchorRef, ClaimId, EvidenceCutId},
    lane::{LicenceLane, Taint},
    time::{UtcMillis, witness::RecordStamp},
};
use frr_ingest::{excerpts::Excerpts, narn, narn_set::Coherence};
use frr_net::{
    cache::{Access, Denied},
    carrier::anchor_id,
    coverage::ReleasePin,
    ledger::LedgerStore,
    parity::{NarnProjector, READ_SCOPE},
    schema::{
        Admissibility, AnchorId, AttrKey, AttrSet, Determinism, FirstKnown, Graph, Ledger, Level,
        NetClaim, NetClaimSpec, NetSelection, NetTime, NetValue, ProjectionReceipt,
        ProjectionRequest, Region, ReleaseId, Subject, ValidBasis, ValidSpan, ViewMode,
    },
    valid_time::Evidence,
};
use frr_src::{
    Registry,
    taint::{InputManifest, Principal, ReadSet, Readable, Store, taint_of},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

pub(super) type Roots = BTreeMap<String, String>;
pub(super) const RECIPE: &str = "incident-main-tracks/1";
const FIELD: &str = "incident_tracks";

macro_rules! input {
    ($source:literal, $file:literal) => {
        include_bytes!(concat!(
            "../../../../fixtures/ingest/",
            $source,
            "/1.0/",
            $file,
            ".json"
        ))
    };
}

pub(super) fn provision(root: &Path) {
    let open = root.join("store/open/narn");
    fs::create_dir_all(&open).unwrap();
    fs::write(open.join("lines"), input!("SRC-NA-001", "page-1")).unwrap();
    fs::write(open.join("nodes"), input!("SRC-NA-002", "page-1")).unwrap();
}

struct Open(Taint);
impl Access for Open {
    fn authorize(&self, req: &ProjectionRequest) -> Result<(), Denied> {
        if req.lane_ceiling != LicenceLane::Open || !self.0.publishable_open() {
            return Err(Denied("Open recipe and Open principal required"));
        }
        Ok(())
    }
}

fn request(level: Level) -> ProjectionRequest {
    ProjectionRequest {
        level,
        mode: ViewMode::Record,
        as_of: AsOf::new(
            AnchorRef::from_digest(hash(b"live-anchor")),
            UtcMillis::new(ADMITTED_AT),
            InformationCut::TwinRecord,
            None,
        ),
        selection: NetSelection::AsKnown,
        region: Region("US,MX,CA".into()),
        attrs: AttrSet(BTreeSet::from([AttrKey::new(FIELD).unwrap()])),
        lane_ceiling: LicenceLane::Open,
        det: Determinism::D0,
    }
}

struct Incident {
    anchor: AnchorId,
    arc: i64,
    tracks: i64,
}

// Choose real, distinct rows whose first node survives both contractions.
// Neither the seed nor the condition label is appended to an output hash.
fn candidates(set: &NarnSet, p: &NarnProjector<'_>, empty: &Ledger) -> Vec<Incident> {
    let [meso, coarse] =
        [Level::Meso, Level::Macro].map(|level| p.record(empty, &request(level)).unwrap().graph);
    let mut choices = BTreeMap::new();
    for row in &set.lines_rows.rows {
        let Some(tracks @ 1..) = row.tracks else {
            continue;
        };
        let anchor = anchor_id(&set.nodes, u32::try_from(row.from_node).unwrap());
        if meso.anchors().contains(&anchor) && coarse.anchors().contains(&anchor) {
            choices.entry(tracks).or_insert(Incident {
                anchor,
                arc: row.arc,
                tracks,
            });
        }
    }
    assert_eq!(
        choices.len(),
        2,
        "need distinct single and double track candidates"
    );
    choices.into_values().collect()
}

fn observation(set: &NarnSet, row: &Incident, value: NetValue, taint: Taint) -> NetClaim {
    let at = UtcMillis::new(ADMITTED_AT);
    let identity = hash(format!("{RECIPE}/{}:{}", set.lines.snapshot.0, row.arc).as_bytes());
    NetClaim::from_computed(NetClaimSpec {
        id: ClaimId::from_digest(identity),
        subject: Subject::Anchor(row.anchor),
        attr: AttrKey::new(FIELD).unwrap(),
        value: ClaimValue::Exact(value),
        support: Support::new(
            SpatialSupport::Aggregate(AggregateRef::from_digest(identity)),
            PeriodRef::from_digest(hash(b"week-0-capture")),
            PopulationRef::from_digest(hash(b"excerpt-lines")),
        ),
        additivity: Additivity::NonAdditive,
        evidence: EvidenceClass::Reported,
        color: EvidenceColour::Unrated,
        state: KnowledgeState::Identified(IdentificationRef::from_digest(identity)),
        taint,
        admissibility: Admissibility::Admitted(LicenceLane::Open),
        time: NetTime {
            valid: ValidSpan {
                window: ValidWindow::new(TimeBound::Open, TimeBound::Open).unwrap(),
                start_basis: ValidBasis::Unknown,
                end_basis: ValidBasis::Unknown,
            },
            first_known: FirstKnown {
                last_without: None,
                first_with: set.lines.clone(),
                retrieved_at: UtcMillis::new(set.receipt.lines.retrieved_at_ms),
                reconstructed: false,
            },
            published: None,
            recorded: RecordStamp::new_checked(at, AnchorRef::from_digest(hash(b"live-anchor"))),
        },
        provenance: Provenance::new(
            vec![],
            vec![],
            Some(RecipeRef::from_digest(hash(RECIPE.as_bytes()))),
            EvidenceCutId::from_digest(hash(b"resolved-cut")),
            ReadSetRef::from_digest(hash(&set.lines.canonical_bytes())),
            ReadSetRef::from_digest(hash(b"store/open/narn")),
            vec![],
        ),
        supersedes: None,
    })
}

fn record(roots: &mut Roots, name: &str, graph: &Graph, receipt: &ProjectionReceipt, claims: u64) {
    assert!(receipt.taint.publishable_open());
    assert_eq!(receipt.det, Determinism::D0);
    assert_eq!(receipt.counts.claims, claims);
    assert!(!graph.edges().is_empty());
    roots.insert(format!("{name}_graph"), graph.digest().to_string());
    roots.insert(name.into(), receipt.merkle_root.to_string());
    roots.insert(format!("{name}_receipt"), receipt.digest().to_string());
}

// Only the two planted negative controls supply a value or override selection.
// Both still go through the same admissions, ledger, projection and receipt code.
pub(super) enum Plant {
    Clean,
    Copy(&'static str),
    SelectSecond(bool),
}

pub(super) fn run(root: &Path, seed: u8, plant: Plant) -> Roots {
    let reads = ReadSet::for_principal(&Principal::Recipe {
        lane: LicenceLane::Open,
        manifest: InputManifest {
            inputs: vec![Readable::Store(Store::Open)],
        },
    })
    .unwrap();
    let access = Open(taint_of(&reads, &Registry::default()));
    let open = root.join("store/open/narn");
    let lines = narn::lines(
        input!("SRC-NA-001", "layer"),
        input!("SRC-NA-001", "ids"),
        &[fs::read(open.join("lines")).unwrap()],
    )
    .unwrap();
    let nodes = narn::nodes(
        input!("SRC-NA-002", "layer"),
        input!("SRC-NA-002", "ids"),
        &[fs::read(open.join("nodes")).unwrap()],
    )
    .unwrap();
    let excerpts = Excerpts::load().unwrap();
    let mirror = excerpts.narn_mirror().unwrap();
    let (l, n) = excerpts.narn().unwrap();
    assert_eq!(lines.digest, l.table.digest);
    assert_eq!(nodes.digest, n.table.digest);
    let set = NarnSet::with_members(
        (
            ReleaseId {
                source: narn::lines_schema().source,
                snapshot: l.snapshot,
                published: None,
                data_edit: l.edit,
            },
            lines,
            mirror.manifest().retrieved_at.get(),
        ),
        (
            ReleaseId {
                source: narn::nodes_schema().source,
                snapshot: n.snapshot,
                published: None,
                data_edit: n.edit,
            },
            nodes,
            1_796_018_230_215,
        ),
        false,
        &[READ_SCOPE],
    );
    assert!(matches!(set.receipt.coherence, Coherence::Mixed { .. }));
    let p = NarnProjector {
        carrier: set.projector(),
        mirror: Some(&mirror),
        access: &access,
        pin: ReleasePin {
            gate: &set.gate,
            lines_path: "open/narn/lines",
            nodes_path: "open/narn/nodes",
            manifest: &set.manifest,
            receipt: &set.receipt,
            lines: &set.lines_rows,
            nodes: &set.nodes_rows,
        },
    };
    let mut book = Ledger::empty(hash(b"ledger-genesis"));
    let rows = candidates(&set, &p, &book);
    let index = match plant {
        Plant::SelectSecond(branch) => usize::from(branch),
        _ => usize::from(seed) % rows.len(),
    };
    let chosen = &rows[index];
    let value = match plant {
        Plant::Copy(tag) => NetValue::Text(tag.into()),
        _ => NetValue::Int(chosen.tracks),
    };
    let claim = observation(&set, chosen, value, access.0.clone());
    book.admit(
        vec![claim],
        Evidence {
            instruments: &BTreeMap::new(),
            lags: &BTreeMap::new(),
        },
    )
    .unwrap();
    let mut roots = BTreeMap::from([
        ("carrier".into(), set.narn.carrier.root().to_string()),
        (
            "macro_carrier".into(),
            set.narn.macro_carrier.root().to_string(),
        ),
        ("claims".into(), book.version().root.to_string()),
        ("ledger".into(), hash(&book.canonical_bytes()).to_string()),
        ("lines".into(), set.lines.snapshot.0.to_string()),
        ("nodes".into(), set.nodes.snapshot.0.to_string()),
    ]);
    for (name, level) in [("meso", Level::Meso), ("macro", Level::Macro)] {
        let view = p.record(&book, &request(level)).unwrap();
        assert_eq!(view.receipt.coherence, set.admitted.coherence);
        assert_eq!(view.receipt.twin_version, book.version());
        record(&mut roots, name, &view.graph, &view.receipt, 1);
    }
    let mut req = request(Level::Meso);
    req.attrs.0.clear();
    req.selection = NetSelection::SourceRelease(set.lines.clone());
    req.mode = ViewMode::NarnParity(set.lines.clone());
    let parity = p.replay(&book, &req).unwrap();
    assert_eq!(parity.features().len(), 20);
    assert_eq!(parity.receipt().coherence, set.admitted.coherence);
    record(&mut roots, "narn", parity.graph(), parity.receipt(), 0);
    roots.insert("narn_features".into(), parity.feature_root().to_string());
    roots
}

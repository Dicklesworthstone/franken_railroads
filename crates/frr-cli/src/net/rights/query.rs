//! The shared answer renderer and the unbound, offline junction control.
use std::collections::BTreeSet;

use frr_core::{
    ContentHash,
    ids::AnchorRef,
    key::{Sha256, SnapshotId},
    lane::SrcId,
    quantity::Mm,
    time::{UtcMillis, witness::RecordStamp},
};
use frr_net::{
    rights::{
        When,
        graph::{Basis, Grant, Operation, Register, Rule, Site},
        view::{self, Answer, Request},
    },
    schema::{
        AnchorId, ClaimId, FacilityId, FirstKnown, GeometryVersionId, Graph, HandoffStatus,
        InstrumentRef, Interchange, InterchangeId, InterchangeKind, Jurisdiction, Level,
        LinkBirthKey, LinkIdRegistry, LinkVersionRef, NetTime, PartyId, PointRef, ReleaseId, Right,
        RightId, RightKind, SpanRef, TimeBound, TrScope, TrackSlot, ValidBasis, ValidSpan,
        ValidWindow,
        rights::{DirectedSpan, EndpointPair, OperatingAction, TravelDirection},
    },
    traversal::Turn,
};
use serde_json::{Value, json};

fn evidence(id: u8) -> ClaimId {
    ClaimId::from_digest(ContentHash::hash(&[b'Q', id]))
}
fn pair(from: u128, to: u128) -> EndpointPair {
    EndpointPair {
        origin: FacilityId::new(from),
        destination: FacilityId::new(to),
    }
}
pub(super) fn answer(a: &Answer) -> Value {
    // Facility and right IDs are u128. Only the small, fixed identifiers
    // from this control have an existing numeric wire representation.
    let key = |id: u128| match a.origin {
        view::Origin::Record(_) => json!(id.to_string()),
        view::Origin::Control => json!(id),
    };
    let legs:Vec<_>=a.legs.iter().map(|l|json!({
        "right":key(l.right.get()), "operator":l.operator.get(),"commercial":l.commercial.map(PartyId::get),
        "handoff":l.handoff.map(InterchangeId::get),
        "instrument":l.instrument.map(|i|i.digest().to_string()), "evidence":l.evidence.digest().to_string(),
        "handoff_evidence":l.handoff_evidence.iter().map(|i|i.digest().to_string()).collect::<Vec<_>>(),
        "route":l.route.iter().map(|s|json!({"span":ContentHash::hash(&s.span.canonical_bytes()).to_string(),
            "direction":format!("{:?}",s.direction)})).collect::<Vec<_>>()
    })).collect();
    let findings: Vec<_> = a
        .findings
        .iter()
        .map(|f| {
            json!({
                "predicate":format!("{:?}",f.predicate),"permission":format!("{:?}",f.state),
                "leg":f.leg,"right":f.right.map(|r|key(r.get())), "repair":f.repair,
                "evidence":f.evidence.iter().map(|id|id.digest().to_string()).collect::<Vec<_>>()
            })
        })
        .collect();
    let connectivity = match &a.connectivity {
        view::Connectivity::Path(path) => {
            json!({"state":"Path","spans":path.iter().map(|d|ContentHash::hash(&d.span.canonical_bytes()).to_string()).collect::<Vec<_>>()})
        }
        other => json!({"state":format!("{other:?}")}),
    };
    json!({"permission":format!("{:?}",a.permission),"findings":findings,"legs":legs,
        "connectivity":connectivity,"physical_examined":a.physical_examined,
        "adjacency":a.adjacency.iter().map(|h|json!({"facility":key(h.facility.get()),"from":key(h.from.get()),"to":key(h.to.get())})).collect::<Vec<_>>(),
        "physical":a.physical.keys().map(|r|key(r.get())).collect::<Vec<_>>(),
        "considered_handoffs":a.handoffs.iter().map(|id|id.get()).collect::<Vec<_>>(),
        "accepted_handoffs":a.legs.iter().filter_map(|l|l.handoff.map(InterchangeId::get)).collect::<Vec<_>>(),
        "examined":a.examined,"exhausted":a.exhausted})
}

/// Use a sentinel namespace for this synthetic graph. No claim is added
/// to the ledger and the fixture has no identity in the admission store.
pub(super) fn run() -> Option<Value> {
    let mut register = Register::default();
    let snapshot = SnapshotId(Sha256([40; 32]));
    let mut ids = LinkIdRegistry::default();
    let mut span = |index: u64| {
        let start = AnchorId::new(u128::from(index));
        let end = AnchorId::new(u128::from(index) + 1);
        let len = Mm::new(index * 1000);
        let key = LinkBirthKey::generated(snapshot, start, end, index, Mm::ZERO, len).ok()?;
        let link = ids.mint(&key).ok()?;
        let version = LinkVersionRef {
            link,
            geometry_version: GeometryVersionId::new(ContentHash::hash(&index.to_be_bytes())),
        };
        SpanRef::linear(version, Mm::ZERO, len, TrackSlot::Corridor).ok()
    };
    let (a, b) = (span(1)?, span(2)?);
    let [first, mid, last] = [1, 2, 3].map(AnchorId::new);
    let graph = Graph::new(
        Level::Meso,
        vec![first, mid, last],
        vec![(a.link().link, first, mid), (b.link().link, mid, last)],
        vec![a, b],
    )
    .ok()?;
    let turns = BTreeSet::from([Turn::new(mid, a.link().link, b.link().link)]);
    let point = |s: SpanRef, at_end| {
        PointRef::new(
            s.link(),
            if at_end { s.end() } else { s.start() },
            s.track(),
            None,
        )
        .ok()
    };
    let junction = point(a, true)?;
    for (id, at) in [(1u8, point(a, false)?), (2, junction), (3, point(b, true)?)] {
        register
            .site(
                FacilityId::new(id.into()),
                Site {
                    at,
                    country: Jurisdiction::Us,
                    evidence: evidence(id),
                },
            )
            .ok()?;
    }
    let known = UtcMillis::new(0);
    let time = NetTime {
        valid: ValidSpan {
            window: ValidWindow::new(
                TimeBound::Exact(known),
                TimeBound::Exact(UtcMillis::new(100)),
            )
            .ok()?,
            start_basis: ValidBasis::Unknown,
            end_basis: ValidBasis::Unknown,
        },
        first_known: FirstKnown {
            last_without: None,
            first_with: ReleaseId {
                source: SrcId::new("SRC-NA-000").ok()?,
                snapshot,
                published: None,
                data_edit: None,
            },
            retrieved_at: known,
            reconstructed: false,
        },
        published: None,
        recorded: RecordStamp::new_checked(known, AnchorRef::from_digest(graph.digest())),
    };
    let [x, y] = [1, 2].map(PartyId::new_checked);
    for (i, s, holder, scope) in [(1u8, a, x, TrScope::Overhead), (2, b, y, TrScope::Local)] {
        let edge = u128::from(i);
        let right = Right {
            id: RightId::new(edge),
            holder,
            grantor: None,
            kind: RightKind::TrackageRights { scope },
            scope: vec![s],
            time: time.clone(),
            instrument: Some(InstrumentRef::new(evidence(10 + i).digest())),
            restrictions: vec![],
        };
        let operation = Operation {
            from_to: pair(edge, edge + 1),
            route: vec![DirectedSpan {
                span: s,
                direction: TravelDirection::Increasing,
            }],
            commercial: Some(holder),
            endpoints: vec![],
            passage_length: None,
        };
        register
            .grant(Grant {
                right,
                basis: Basis::Instrument(Rule::Determination(evidence(20 + i))),
                evidence: evidence(30 + i),
                operation: Some(operation),
            })
            .ok()?;
    }
    let parties = BTreeSet::from([x, y]);
    let candidate = Interchange {
        id: InterchangeId::new_checked(1),
        facility: FacilityId::new(2),
        at: junction,
        parties: parties.clone(),
        kind: InterchangeKind::Junction,
        crossing: None,
        basis: evidence(41),
        status: HandoffStatus::Candidate {
            adjacency: evidence(42),
        },
        ca_interchange: None,
    };
    register.handoff(candidate.clone()).ok()?;
    let service = |to, action| Request {
        carrier: x,
        shipper: None,
        endpoints: pair(1, to),
        traffic: "grain".into(),
        action,
        budget: 8,
    };
    let at = UtcMillis::new(50);
    let transfer = service(3, OperatingAction::Interchange);
    let [transit, local, adjacent] = view::controls(
        &graph,
        &turns,
        &register,
        at,
        When::At(at),
        [
            service(2, OperatingAction::Transit),
            service(2, OperatingAction::Setout),
            transfer.clone(),
        ],
    )
    .ok()?;
    register
        .handoff(Interchange {
            id: InterchangeId::new_checked(2),
            basis: evidence(43),
            status: HandoffStatus::Confirmed {
                parties,
                custody_change: evidence(44),
                scope: vec![a, b],
                valid: Box::new(time.valid),
                evidence: vec![evidence(45)],
            },
            ..candidate
        })
        .ok()?;
    let [confirmed] =
        view::controls(&graph, &turns, &register, at, When::At(at), [transfer]).ok()?;
    Some(json!({
        "verb":"net.rights","op":"query","served":true,"support":"SyntheticControl","admitted":false,
        "fixture":"overhead-local-v1","graph_digest":graph.digest().to_string(),"carrier":x.get(),
        "traffic":"grain","as_of_ms":at.get(),"effective_ms":at.get(),
        "transit":answer(&transit),"local":answer(&local),"adjacent":answer(&adjacent),"confirmed":answer(&confirmed)
    }))
}

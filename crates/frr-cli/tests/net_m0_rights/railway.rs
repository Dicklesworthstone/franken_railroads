//! One topology for every rights question. 1--3 is the short overhead
//! line. 1--2--3 and 1--6--3 are the longer joint services. At the
//! diamond the 4--3 approach has no turn onto the other tracks.
use super::manifest::{self, PIN, Stub, frozen, stub};
use frr_core::{
    ContentHash,
    ids::AnchorRef,
    key::{Sha256, SnapshotId},
    lane::SrcId,
    time::{UtcMillis, witness::RecordStamp},
};
use frr_net::{
    rights::{
        HalfOpenCivil, When,
        graph::{Basis, Grant, Operation, Register, Site},
        view::{self, Answer, Origin, Request},
    },
    schema::{
        AnchorId, ClaimId, EndpointBasis, FacilityId, FirstKnown, Graph, HandoffStatus,
        Interchange, InterchangeId, InterchangeKind, Jurisdiction, Level, NetTime, PartyId,
        PointRef, ReleaseId, Restriction, Right, RightId, RightKind, SpanRef, TrScope, ValidBasis,
        ValidSpan, ValidWindow,
        rights::{
            DirectedSpan, EndpointConstraint, EndpointPair, OperatingAction, TravelDirection,
        },
    },
    traversal::Turn,
};
use std::collections::BTreeSet;

pub const HOUR: i64 = 3_600_000;
pub const TEN: i64 = 10 * HOUR;
pub fn at(t: i64) -> When {
    When::At(UtcMillis::new(t))
}
pub fn during(a: i64, b: i64) -> When {
    When::During(HalfOpenCivil::new(UtcMillis::new(a), UtcMillis::new(b)).unwrap())
}
pub fn party(i: u64) -> PartyId {
    PartyId::new_checked(i)
}
pub fn freight(action: OperatingAction) -> Request {
    Request {
        carrier: party(1),
        shipper: Some(party(70)),
        endpoints: pair(1, 3),
        traffic: "grain".into(),
        action,
        budget: 32,
    }
}
pub fn pair(a: u128, b: u128) -> EndpointPair {
    EndpointPair {
        origin: FacilityId::new(a),
        destination: FacilityId::new(b),
    }
}
pub fn span(number: usize) -> SpanRef {
    frozen().links[number - 1].2
}
pub fn directed(span: SpanRef) -> DirectedSpan {
    DirectedSpan {
        span,
        direction: TravelDirection::Increasing,
    }
}
pub fn proof(s: &str) -> ClaimId {
    ClaimId::from_digest(ContentHash::hash(format!("{PIN} {s}").as_bytes()))
}
pub fn validity(window: ValidWindow) -> ValidSpan {
    ValidSpan {
        window,
        start_basis: ValidBasis::Unknown,
        end_basis: ValidBasis::Unknown,
    }
}
pub fn clock(rule: &Stub) -> NetTime {
    let origin = UtcMillis::new(0);
    NetTime {
        valid: validity(rule.receipt.window),
        first_known: FirstKnown {
            last_without: None,
            first_with: ReleaseId {
                source: SrcId::new("SRC-NA-000").unwrap(),
                snapshot: SnapshotId(Sha256([65; 32])),
                published: None,
                data_edit: None,
            },
            retrieved_at: origin,
            reconstructed: false,
        },
        published: None,
        recorded: RecordStamp::new_checked(
            origin,
            AnchorRef::from_digest(ContentHash::hash(PIN.as_bytes())),
        ),
    }
}

fn point(s: SpanRef, last: bool) -> PointRef {
    PointRef::new(
        s.link(),
        if last { s.end() } else { s.start() },
        s.track(),
        None,
    )
    .unwrap()
}

// The fixed instrument identifies each gate on its enrolled link. Two
// directed spans can meet at a gate without sharing a link version.
fn gate(n: u128) -> PointRef {
    match n {
        1 => point(span(1), false),
        2 => point(span(1), true),
        3 | 5 => point(span(2), true),
        4 => point(span(4), false),
        6 => point(span(5), true),
        _ => panic!("unenrolled gate {n}"),
    }
}

pub struct Railway {
    graph: Graph,
    turns: BTreeSet<Turn>,
    pub book: Register,
}

impl Railway {
    pub fn new(country: Jurisdiction) -> Self {
        let mut book = Register::default();
        for n in 1..=6 {
            book.site(
                FacilityId::new(n),
                Site {
                    at: gate(n),
                    country,
                    evidence: proof(&format!("endpoint {n}")),
                },
            )
            .unwrap();
        }
        let edges = &frozen().links;
        let anchors = edges
            .iter()
            .flat_map(|(x, y, _)| [*x, *y])
            .collect::<BTreeSet<_>>();
        let graph = Graph::new(
            Level::Meso,
            anchors.into_iter().collect(),
            edges
                .iter()
                .map(|(x, y, s)| (s.link().link, *x, *y))
                .collect(),
            edges.iter().map(|(_, _, s)| *s).collect(),
        )
        .unwrap();
        let turns = BTreeSet::from([
            Turn::new(AnchorId::new(2), span(1).link().link, span(2).link().link),
            Turn::new(AnchorId::new(6), span(5).link().link, span(6).link().link),
        ]);
        Self { graph, turns, book }
    }
    pub fn grant(&mut self, id: u128, carrier: u64, key: &str) {
        let st = stub(key);
        let receipt = &st.receipt;
        let s = receipt.span;
        let (x, y, _) = frozen().links.iter().find(|(_, _, a)| *a == s).unwrap();
        let endpoints = pair(x.get(), y.get());
        let mode = receipt.operation.movement_kinds[0].as_str();
        let kind = match mode {
            "paso" | "local" => RightKind::TrackageRights {
                scope: TrScope::Local,
            },
            "overhead" => RightKind::TrackageRights {
                scope: TrScope::Overhead,
            },
            "arrastre" => RightKind::Haulage,
            "interswitch" => RightKind::Interswitching,
            _ => panic!("non-operating receipt {key}"),
        };
        let terms = st.predicate.split('|').collect::<Vec<_>>();
        assert_eq!(terms[0], format!("{}>{}", x.get(), y.get()));
        assert_eq!(terms[1], "grain");
        if matches!(mode, "paso" | "arrastre") {
            assert_eq!(terms[2], s.length().get().to_string());
            assert_eq!(terms[3], "increasing");
        }
        let right = Right {
            id: RightId::new(id),
            holder: party(carrier),
            grantor: matches!(mode, "paso" | "arrastre").then(|| party(2)),
            kind,
            scope: vec![s],
            time: clock(st),
            instrument: receipt.authority,
            restrictions: vec![
                Restriction::TrafficClass {
                    allowed: vec![terms[1].to_owned()],
                },
                Restriction::Direction {
                    with_increasing_s: true,
                },
                Restriction::EndpointRelation {
                    basis: EndpointBasis::OperatingLeg,
                    origin: gate(x.get()),
                    destination: gate(y.get()),
                },
            ],
        };
        let mut operation = Operation {
            from_to: endpoints,
            route: vec![directed(s)],
            commercial: Some(party(carrier)),
            endpoints: vec![EndpointConstraint {
                basis: EndpointBasis::OperatingLeg,
                endpoints,
            }],
            passage_length: None,
        };
        if matches!(mode, "paso" | "arrastre") {
            operation.passage_length = Some(s.length());
            operation.endpoints.push(EndpointConstraint {
                basis: EndpointBasis::Shipment,
                endpoints,
            });
        }
        self.book
            .grant(Grant {
                right,
                basis: Basis::Instrument(st.rule()),
                evidence: st.claim(),
                operation: Some(operation),
            })
            .unwrap();
    }

    pub fn change(&mut self, id: u32, station: u128, confirmed: bool, interchange: Option<&Stub>) {
        let (a, b) = match station {
            2 => (span(1), span(2)),
            6 => (span(5), span(6)),
            _ => panic!("unexpected junction"),
        };
        let parties = BTreeSet::from([party(1), party(2)]);
        let evidence = |s: &str| proof(&format!("{station} {s}"));
        let status = if confirmed {
            HandoffStatus::Confirmed {
                parties: parties.clone(),
                custody_change: evidence("custody"),
                scope: vec![a, b],
                valid: Box::new(validity(
                    self.book
                        .rights()
                        .find(|g| g.right.scope == [a])
                        .unwrap()
                        .right
                        .time
                        .valid
                        .window,
                )),
                evidence: std::iter::once(evidence("transfer"))
                    .chain(interchange.map(Stub::claim))
                    .collect(),
            }
        } else {
            HandoffStatus::Candidate {
                adjacency: evidence("connected"),
            }
        };
        self.book
            .handoff(Interchange {
                id: InterchangeId::new_checked(id),
                facility: FacilityId::new(station),
                at: point(a, true),
                parties,
                kind: InterchangeKind::Junction,
                crossing: None,
                basis: evidence("junction"),
                status,
                ca_interchange: interchange
                    .filter(|st| st.premise() == "applies")
                    .map(Stub::claim),
            })
            .unwrap();
    }

    pub fn run(&self, q: &Request, when: When) -> Answer {
        let [result] = view::controls(
            &self.graph,
            &self.turns,
            &self.book,
            UtcMillis::new(22 * HOUR),
            when,
            [q.clone()],
        )
        .unwrap();
        assert_eq!(result.origin, Origin::Control);
        assert!(result.examined + result.physical_examined <= q.budget);
        let mut refs = vec![];
        for l in &result.legs {
            let g = self.book.right(l.right).unwrap();
            let st = manifest::frozen()
                .rules
                .values()
                .find(|s| s.claim() == g.evidence)
                .expect("unstubbed service");
            assert_eq!(
                st.premise(),
                "applies",
                "a negative ruling served as a grant"
            );
            assert_eq!(l.when, when);
            assert_eq!(l.rule, Some(st.rule()));
            assert_eq!(l.instrument, st.receipt.authority);
            assert_eq!(l.evidence, st.claim());
            assert_eq!(l.route, [directed(st.receipt.span)]);
            refs.push(st.receipt.receipt_ref().0.to_string());
        }
        eprintln!(
            "PO-NET-17 synthetic manifest={PIN} request={q:?} time={when:?} permission={:?} scoped_rules={refs:?} candidates={:?} findings={:?}",
            result.permission, result.handoffs, result.findings
        );
        result
    }
}

//! BD-0040. Declared chart, authority and admissions on an excerpt.
//! Exercise Cab with real dated projections, including the negative answers.
use super::{
    cases::{self, DAY, Grant, T0, claim_id, hash, pinned},
    ledger::{admit, seed},
    narn_fixture::NarnSet,
    structural::structural_for,
};
use frr_claim::{ClaimValue, FixtureEvidence, Provenance, ReadSetRef, RecipeRef};
use frr_cli::RightsRead;
use frr_core::{
    ids::EvidenceCutId,
    lane::{AttributionId, Taint},
    time::{
        CivilDate, CivilInstant, LocalDateTime, LocalTime, LocalTimeEvidence, SourceArtifactRef,
        UtcMillis, ZoneRulesId,
    },
};
use frr_net::{
    admitted::{LoadedNarn, NarnReader},
    dated::PHYSICAL_USE,
    parity::{NarnProjector, READ_SCOPE},
    project::ValidAtInputs,
    rights::{
        When,
        graph::{Basis, Grant as Authority, Operation, Register, Rule, Site},
        parity as rights,
        view::Request,
    },
    schema::{
        AttrKey, FacilityId, Jurisdiction, Ledger, NetClaim, NetSelection, NetValue, PartyId,
        PointRef, ProjectionRequest, Restriction, Right, RightId, RightKind, Subject, TrScope,
        rights::{DirectedSpan, EndpointPair, OperatingAction, TravelDirection},
    },
};
use std::{cell::Cell, collections::BTreeSet};

pub(super) const SCOPES: &[&str] = &[READ_SCOPE, rights::READ_SCOPE];
pub(super) const RIGHT: u128 = u128::MAX - 5;

pub(super) fn load<'a>(
    set: &'a NarnSet,
    store: &frr_ingest::CommittedSnapshots,
    access: &Grant,
    req: &ProjectionRequest,
) -> (LoadedNarn, NarnReader<'a>) {
    let source = NarnReader {
        gate: &set.gate,
        lines_path: "open/narn/lines",
        nodes_path: "open/narn/nodes",
    };
    let loaded = source
        .load(
            &set.manifest,
            &set.receipt,
            store,
            access,
            req,
            Taint::default(),
        )
        .unwrap();
    (loaded, source)
}

pub(super) fn trial<T>(
    scopes: &[&str],
    check: impl FnOnce(RightsRead<'_>, &Grant, &Ledger) -> T,
) -> T {
    let (set, store) = structural_for(scopes);
    let access = Grant(Cell::new(true));
    let evidence = FixtureEvidence::new();
    let instant = CivilInstant::new(
        LocalDateTime::new(
            CivilDate::new(2026, 1, 2).unwrap(),
            LocalTime::new(0, 0, 0, 0).unwrap(),
        ),
        ZoneRulesId::new("Etc/UTC").unwrap(),
        hash(b"tzdata-2026a"),
        LocalTimeEvidence::None,
    );
    let at = UtcMillis::new(T0 + DAY);
    let mut req = cases::request();
    req.selection = NetSelection::ValidAt { t: instant.clone() };
    req.attrs.0 = NarnProjector::traversal_attributes();
    let (loaded, source) = load(&set, &store, &access, &req);
    let prior = pinned(&set, &access);
    let mut projector = loaded.projector(
        source,
        &access,
        prior.carrier.cut,
        prior.carrier.staleness.clone(),
    );
    let (template, mut instruments) = seed(
        &set,
        Some(SourceArtifactRef::from_digest(hash(b"service chart"))),
    );
    // Operating authority and physical availability have the same dates
    // but independent evidence and independent withdrawal.
    let operating = frr_net::schema::InstrumentRef::new(hash(b"local operating grant"));
    let chart = *instruments.values().next().unwrap();
    assert!(instruments.insert(operating, chart).is_none());
    let validity = frr_net::valid_time::Evidence {
        instruments: &instruments,
        lags: &std::collections::BTreeMap::new(),
    };
    projector.carrier.valid_at = Some(ValidAtInputs {
        instant: &instant,
        at,
        evidence: &evidence,
        validity,
    });
    let physical = projector.dated(&cases::prior(), &req, &store).unwrap();
    let span = physical
        .graph()
        .spans()
        .iter()
        .copied()
        .find(|s| s.start().period().is_none() && s.length().get() > 0)
        .unwrap();
    let service = Request {
        carrier: PartyId::new_checked(9),
        shipper: None,
        endpoints: EndpointPair {
            origin: FacilityId::new(u128::MAX - 1),
            destination: FacilityId::new(u128::MAX),
        },
        traffic: "grain".into(),
        action: OperatingAction::Setout,
        budget: 8,
    };
    let mut register = Register::default();
    let mut operating_time = template.time.clone();
    operating_time.valid.start_basis = frr_net::schema::ValidBasis::Instrument(operating);
    operating_time.valid.end_basis = frr_net::schema::ValidBasis::Instrument(operating);
    let row = |n, subject, attr: &str, value| {
        let mut spec = template.clone();
        if matches!(subject, Subject::Right(_)) {
            spec.time = operating_time.clone();
        }
        spec.id = claim_id(n);
        spec.subject = subject;
        spec.attr = AttrKey::new(attr).unwrap();
        spec.value = ClaimValue::Exact(value);
        spec
    };
    let mut claims = vec![row(
        1,
        Subject::Span(span),
        PHYSICAL_USE,
        NetValue::Text("InService".into()),
    )];
    for (id, f, position) in [
        (2, service.endpoints.origin, span.start()),
        (3, service.endpoints.destination, span.end()),
    ] {
        let site = Site {
            at: PointRef::new(span.link(), position, span.track(), None).unwrap(),
            country: Jurisdiction::Us,
            evidence: claim_id(id),
        };
        register.site(f, site).unwrap();
        claims.push(row(
            id,
            Subject::Facility(f),
            "facility_binding",
            NetValue::Hash(site.digest()),
        ));
    }
    let right = Right {
        id: RightId::new(RIGHT),
        holder: service.carrier,
        grantor: None,
        kind: RightKind::TrackageRights {
            scope: TrScope::Local,
        },
        scope: vec![span],
        time: operating_time.clone(),
        instrument: Some(operating),
        restrictions: vec![Restriction::TrafficClass {
            allowed: vec![service.traffic.clone()],
        }],
    };
    let subject = Subject::Right(right.id);
    let mut document = row(6, subject, "docket", NetValue::Hash(hash(b"test docket")));
    document.taint = Taint::new(
        BTreeSet::from([AttributionId::new(hash(b"docket attribution"))]),
        false,
        BTreeSet::new(),
    );
    let mut determination = row(
        4,
        subject,
        "right_determination",
        NetValue::Hash(hash(&right.canonical_bytes())),
    );
    determination.provenance = Provenance::new(
        vec![document.id],
        vec![],
        Some(RecipeRef::from_digest(hash(b"fixture determination"))),
        EvidenceCutId::from_digest(hash(b"fixture cut")),
        ReadSetRef::from_digest(hash(b"fixture docket")),
        ReadSetRef::from_digest(hash(b"Open")),
        vec![],
    );
    let authority = Authority {
        right,
        basis: Basis::Instrument(Rule::Determination(determination.id)),
        evidence: claim_id(5),
        operation: Some(Operation {
            from_to: service.endpoints,
            route: vec![DirectedSpan {
                span,
                direction: TravelDirection::Increasing,
            }],
            commercial: Some(service.carrier),
            endpoints: vec![],
            passage_length: Some(span.length()),
        }),
    };
    let grant = row(5, subject, "right", NetValue::Hash(authority.digest()));
    register.grant(authority).unwrap();
    claims.extend([document, determination, grant.clone()]);
    let ledger = admit(
        claims
            .iter()
            .cloned()
            .map(NetClaim::from_computed)
            .collect(),
        &instruments,
    );
    let mut replacement = grant;
    replacement.supersedes = Some(replacement.id);
    replacement.id = claim_id(7);
    claims.push(replacement);
    let superseded = admit(
        claims.into_iter().map(NetClaim::from_computed).collect(),
        &instruments,
    );
    let reader = RightsRead {
        projector: &projector,
        ledger: &ledger,
        projection: &req,
        snapshots: &store,
        registry: &register,
        when: When::At(at),
        service: &service,
        taint: &Taint::default(),
    };
    check(reader, &access, &superseded)
}

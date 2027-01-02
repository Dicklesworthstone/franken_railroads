//! BD-0036 test deployment. One deliberately circular turn inference.
//! The real node capture can establish incidence only. Without a supporting
//! claim a dated query would exercise NoTurnEvidence, missing the join rule.
use super::{admission::ADMITTED_AT, cases, hash, narn_fixture::NarnSet, structural::NODES};
use frr_claim::{
    Additivity, AggregateRef, ClaimValue, EvidenceClass, EvidenceColour, FixtureEvidence,
    IdentificationRef, KnowledgeState, PeriodRef, PopulationRef, Provenance, ReadSetRef, RecipeRef,
    SpatialSupport, Support, TimeBound, ValidWindow,
};
use frr_core::{
    ids::{AnchorRef, EvidenceCutId},
    lane::{LicenceLane, Taint},
    time::{SourceArtifactRef, UtcMillis, witness::RecordStamp},
};
use frr_ingest::BlobRef;
use frr_net::{
    ledger::LedgerStore,
    schema::{
        Admissibility, AttrKey, FirstKnown, InstrumentRef, Ledger, NetClaim, NetClaimSpec, NetTime,
        Subject, ValidBasis, ValidSpan,
    },
    traversal::{self, TURN},
    valid_time::{Evidence, InstrumentEvidence},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn on_join(set: &NarnSet) -> Ledger {
    with_turn(set, None).0
}

/// Synthetic positive control. A genuinely separate chart may decide
/// this turn, even though neither incident span has evidence of service.
pub(super) fn charted(set: &NarnSet) -> (Ledger, BTreeMap<InstrumentRef, InstrumentEvidence>) {
    let chart = SourceArtifactRef::from_digest(hash(b"independent test chart"));
    with_turn(set, Some(chart))
}

fn with_turn(
    set: &NarnSet,
    chart: Option<SourceArtifactRef>,
) -> (Ledger, BTreeMap<InstrumentRef, InstrumentEvidence>) {
    let (claim, instruments) = seed(set, chart);
    (
        admit(vec![NetClaim::from_computed(claim)], &instruments),
        instruments,
    )
}

pub(super) fn seed(
    set: &NarnSet,
    chart: Option<SourceArtifactRef>,
) -> (NetClaimSpec, BTreeMap<InstrumentRef, InstrumentEvidence>) {
    let book = cases::prior();
    let nodes = SourceArtifactRef::from_digest(BlobRef::for_bytes(NODES[2]).digest());
    let view = traversal::dated(
        &set.narn,
        &set.admitted,
        &book,
        traversal::TurnCut {
            as_of: &cases::request().as_of,
            at: UtcMillis::new(cases::T0 + cases::DAY),
            evidence: &FixtureEvidence::new(),
            validity: Evidence {
                instruments: &BTreeMap::new(),
                lags: &BTreeMap::new(),
            },
        },
        &BTreeSet::from([nodes]),
    )
    .unwrap();
    let turn = view.turns.keys().next().expect("fixture junction");
    let known = UtcMillis::new(ADMITTED_AT);
    let mut instruments = BTreeMap::new();
    let (valid, first_with, retrieved_at, recipe) = if chart.is_some() {
        let instrument = InstrumentRef::new(hash(b"fixture instrument"));
        let window = ValidWindow::new(
            TimeBound::Exact(UtcMillis::new(cases::T0)),
            TimeBound::Exact(UtcMillis::new(cases::T0 + 2 * cases::DAY)),
        )
        .unwrap();
        instruments.insert(
            instrument,
            InstrumentEvidence {
                operative: true,
                start: Some(window.start()),
                end: Some(window.end()),
            },
        );
        (
            ValidSpan {
                window,
                start_basis: ValidBasis::Instrument(instrument),
                end_basis: ValidBasis::Instrument(instrument),
            },
            cases::release("SRC-NA-003", 1),
            known,
            hash(b"charted turn"),
        )
    } else {
        (
            ValidSpan {
                window: ValidWindow::new(TimeBound::Open, TimeBound::Open).unwrap(),
                start_basis: ValidBasis::Unknown,
                end_basis: ValidBasis::Unknown,
            },
            set.nodes.clone(),
            UtcMillis::new(set.receipt.nodes.retrieved_at_ms),
            hash(b"join only"),
        )
    };
    let claim = NetClaimSpec {
        id: cases::claim_id(1),
        subject: Subject::Anchor(turn.at),
        attr: AttrKey::new(TURN).unwrap(),
        value: ClaimValue::Exact(turn.value()),
        support: Support::new(
            SpatialSupport::Aggregate(AggregateRef::from_digest(hash(b"fixture junction"))),
            PeriodRef::from_digest(hash(b"fixture period")),
            PopulationRef::from_digest(hash(b"incident links")),
        ),
        additivity: Additivity::Categorical,
        evidence: EvidenceClass::Derived,
        color: EvidenceColour::Estimated,
        state: KnowledgeState::Identified(IdentificationRef::from_digest(hash(b"incidence"))),
        taint: Taint::default(),
        admissibility: Admissibility::Admitted(LicenceLane::Open),
        time: NetTime {
            valid,
            first_known: FirstKnown {
                last_without: None,
                first_with,
                retrieved_at,
                reconstructed: false,
            },
            published: None,
            recorded: RecordStamp::new_checked(
                known,
                AnchorRef::from_digest(hash(b"fixture turn")),
            ),
        },
        provenance: Provenance::new(
            vec![],
            vec![chart.unwrap_or(nodes)],
            Some(RecipeRef::from_digest(recipe)),
            EvidenceCutId::from_digest(hash(b"fixture cut")),
            ReadSetRef::from_digest(if chart.is_some() {
                hash(b"test chart")
            } else {
                hash(b"node page")
            }),
            ReadSetRef::from_digest(hash(b"Open")),
            vec![],
        ),
        supersedes: None,
    };
    (claim, instruments)
}

pub(super) fn admit(
    claims: Vec<NetClaim>,
    instruments: &BTreeMap<InstrumentRef, InstrumentEvidence>,
) -> Ledger {
    let mut book = cases::prior();
    book.admit(
        claims,
        Evidence {
            instruments,
            lags: &BTreeMap::new(),
        },
    )
    .unwrap();
    book
}

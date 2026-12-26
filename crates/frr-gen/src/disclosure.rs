//! The evaluator's disclosure mirror (§14.3–4). The composition root commits
//! typed projections of realized events here, never speculative kernel state.
//! An operator only sees the ordered facts and RNG process named by its card.
//! Publication, access checks and the Waybill envelope stay outside the parser.
mod audit;
mod episode;
mod facts;
mod joint;
pub mod operators;
mod profile;

pub use crate::world::{
    AggregationRuleId, DisclosureMirrorId, DisclosureTransformId, OperatorVersionId,
    RegimeVersionId, ReleaseRuleId,
};
use crate::world::{
    Audience, Delivery, Evaluator, Recipient, SealedWorld, TruthWorld, WorldStreams, WorldUse,
};
pub use audit::*;
pub use episode::*;
pub use facts::*;
use frr_core::{
    Digest,
    ids::{AccessClass, EvidenceCutId, SchemaId},
    key::SnapshotId,
    lane::{RendererVersion, SchemaVersion, SealedRunNamespace, SrcId, SyntheticOrigin, Taint},
    time::Tick,
};
pub use joint::*;
pub use profile::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisclosureRule {
    pub analogue_of: SrcId,
    pub regime: RegimeVersionId,
    pub source_instructions: SnapshotId,
    pub schema: SchemaVersion,
    pub operator: OperatorVersionId,
    pub audience: AccessClass,
    pub support: ReportSupport,
    pub reporting_period: ReportingPeriodRule,
    pub release_and_revision: ReleaseRuleId,
    pub aggregation: AggregationRuleId,
    pub sampling_and_masking: Option<DisclosureTransformId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportSupport {
    Point,
    Segment,
    County,
    State,
    System,
    SystemMonth,
    NamedTerminal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportingPeriodRule {
    Weekly { week_ends: u8 },
    Monthly,
    Annual { fiscal_close: (u8, u8) },
    Irregular,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderError {
    UnpinnedRule,
    UnverifiedSemantics {
        field: String,
    },
    /// The independent commitment to the authorized rows did not match.
    /// No row bytes or answer-key material in the diagnostic.
    ProjectionDigest {
        operator: OperatorVersionId,
    },
    OutOfScope,
    Budget,
}

fn unverified(field: &str) -> RenderError {
    RenderError::UnverifiedSemantics {
        field: field.into(),
    }
}

fn commitment(domain: &str, value: impl Serialize) -> Result<Digest, RenderError> {
    let bytes = serde_json::to_vec(&(domain, value)).map_err(|_| RenderError::UnpinnedRule)?;
    Ok(Digest::hash(&bytes))
}

// Frame opaque bytes directly. In particular rows ["ab", "c"] and
// ["a", "bc"] have the same payload but are distinct reports. Lengths,
// counts and clock values are all fixed-width big endian.
fn frame_bytes(hasher: &mut blake3::Hasher, bytes: &[u8]) {
    hasher.update(&(bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
}

fn batch_digest(
    rule: &DisclosureRule,
    manifest: &ReportManifest,
    rows: &[Vec<u8>],
) -> Result<Digest, RenderError> {
    let header = commitment("frr.disclosure.header/v1", (rule, manifest))?;
    let mut hash = blake3::Hasher::new();
    hash.update(b"frr.disclosure/v1\0");
    hash.update(header.as_bytes());
    hash.update(&(rows.len() as u64).to_be_bytes());
    for row in rows {
        frame_bytes(&mut hash, row);
    }
    Ok(Digest::from_bytes(hash.finalize().into()))
}

const UNSET: Digest = Digest::from_bytes([0; 32]);

impl DisclosureRule {
    pub fn validate(&self) -> Result<(), RenderError> {
        let period_ok = match self.reporting_period {
            ReportingPeriodRule::Weekly { week_ends } => week_ends < 7,
            ReportingPeriodRule::Annual {
                fiscal_close: (month, day),
            } => {
                let max = match month {
                    2 => 29,
                    4 | 6 | 9 | 11 => 30,
                    1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
                    _ => 0,
                };
                (1..=max).contains(&day)
            }
            _ => true,
        };
        if !period_ok
            || self.schema.source != self.analogue_of
            || self.schema.major == 0
            || self.source_instructions.0.to_bytes() == [0; 32]
            || [
                self.operator.digest(),
                self.regime.digest(),
                self.release_and_revision.digest(),
                self.aggregation.digest(),
            ]
            .contains(&UNSET)
            || self
                .sampling_and_masking
                .is_some_and(|v| v.digest() == UNSET)
        {
            return Err(RenderError::UnpinnedRule);
        }
        Ok(())
    }
}

/// Half-open observation interval and exclusive prefix watermark, in scenario ms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ReportWindow {
    pub start_ms: i64,
    pub end_ms: i64,
    pub release_cut_ms: i64,
}

/// Publication and receipt are separate from the instant the prefix is frozen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Release {
    pub window: ReportWindow,
    pub published_ms: i64,
    pub delivered_ms: i64,
    pub recipient: Audience,
}

impl Release {
    fn valid_for(&self, rule: &DisclosureRule) -> bool {
        let w = self.window;
        w.start_ms >= 0
            && w.start_ms < w.end_ms
            && w.end_ms <= w.release_cut_ms
            && w.release_cut_ms <= self.published_ms
            && self.published_ms <= self.delivered_ms
            && match (rule.audience, &self.recipient) {
                (AccessClass::Actor(_), Audience::Public { published, .. }) => {
                    published.get() == self.published_ms
                }
                (AccessClass::Actor(id), Audience::Actor { principal, .. }) => principal.id == id,
                (AccessClass::Actor(id), Audience::Bilateral { parties, .. }) => {
                    parties[0] != parties[1] && parties.iter().any(|p| p.id == id)
                }
                (AccessClass::CriticOnly, Audience::CriticOnly { .. })
                | (AccessClass::TrainerOnly, Audience::TrainerOnly { .. })
                | (AccessClass::EvaluationOnly, Audience::EvaluationOnly) => true,
                _ => false,
            }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum PrefixCoverage {
    Committed,
    Exogenous(EvidenceCutId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Purpose {
    Discovery,
    Qualification,
}

/// Independently prepared canonical rows. The actual operator is run on the
/// example inputs before qualification. Neither expected rows nor approvals
/// are exposed to it via the projection.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ParityExample {
    pub filing: SnapshotId,
    pub window: ReportWindow,
    pub facts: Vec<Vec<u8>>,
    pub expected: Vec<Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OperatorCard {
    pub input_schema: SchemaId,
    pub scope: Digest,
    pub coverage: PrefixCoverage,
    /// For an exogenous operator only, canonical rows keyed by release cut.
    /// Both these bytes and the evidence cut are part of the mirror identity.
    pub precomputed: BTreeMap<i64, Vec<Vec<u8>>>,
    pub reduction: Reduction,
    pub process: u16,
    pub releases: Vec<Release>,
    /// Includes the rule inputs and any precomputed transform dependencies.
    pub reads: Taint,
    /// Unresolved eligibility, dimensional or masking fields.
    pub unverified: BTreeSet<String>,
    pub parity: Option<ParityExample>,
    /// Required for a decision-facing product. The registration is bound
    /// into the same recipe as the clocks and recovery policy.
    pub product: Product,
}

pub trait ObservationOperator {
    fn contract(&self) -> &DisclosureRule;

    /// Operators that bind their own input and release policy retain it
    /// even when registered through the generic interface. Other operators
    /// take their configuration from the registering evaluator.
    fn bound_card(&self) -> Option<&OperatorCard> {
        None
    }

    fn render(
        &self,
        input: AuthorizedTruthProjection<'_>,
        window: &ReportWindow,
        streams: &WorldStreams,
    ) -> Result<RenderedBatch, RenderError>;
}

struct Registration {
    operator: Box<dyn ObservationOperator>,
    rule: DisclosureRule,
    card: OperatorCard,
}

pub struct DisclosureMirror {
    id: DisclosureMirrorId,
    operators: BTreeMap<OperatorVersionId, Registration>,
}

impl DisclosureMirror {
    /// Register before sealing a world. Conversion of civil periods to
    /// scenario-relative cuts belongs to the dated release rule. The exact
    /// schedule, including partial periods and restatements, is committed.
    pub fn register(
        entries: Vec<(Box<dyn ObservationOperator>, OperatorCard)>,
    ) -> Result<Self, RenderError> {
        let mut operators = BTreeMap::new();
        let mut processes = BTreeSet::new();
        for (operator, card) in entries {
            let rule = operator.contract().clone();
            rule.validate()?;
            let id = rule.operator;
            // Check before accepting exogenous coverage, which serves
            // precomputed bytes without calling the operator's render.
            if operator.bound_card().is_some_and(|bound| bound != &card)
                || card.scope == UNSET
                || !processes.insert(card.process)
                || operators.contains_key(&id)
                || card.releases.is_empty()
                || card.releases.iter().any(|r| !r.valid_for(&rule))
                || card
                    .releases
                    .windows(2)
                    .any(|pair| pair[0].window.release_cut_ms >= pair[1].window.release_cut_ms)
                || match card.coverage {
                    PrefixCoverage::Committed => !card.precomputed.is_empty(),
                    PrefixCoverage::Exogenous(_) => {
                        card.reduction == Reduction::VerbatimRows
                            || card.precomputed.len() != card.releases.len()
                            || card
                                .releases
                                .iter()
                                .any(|r| !card.precomputed.contains_key(&r.window.release_cut_ms))
                    }
                }
                || !card.product.matches(&rule, &card.releases)
            {
                return Err(RenderError::UnpinnedRule);
            }
            operators.insert(
                id,
                Registration {
                    operator,
                    rule,
                    card,
                },
            );
        }
        if operators.is_empty() {
            return Err(RenderError::UnpinnedRule);
        }
        let records: Vec<_> = operators.values().map(|r| (&r.rule, &r.card)).collect();
        let id = DisclosureMirrorId::from_digest(commitment("frr.mirror/v1", records)?);
        Ok(Self { id, operators })
    }

    pub fn id(&self) -> DisclosureMirrorId {
        self.id
    }

    pub fn report_processes(&self) -> Vec<u16> {
        self.operators.values().map(|r| r.card.process).collect()
    }

    pub fn card(&self, id: OperatorVersionId) -> Option<&OperatorCard> {
        self.operators.get(&id).map(|r| &r.card)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReportManifest {
    pub scope: Digest,
    pub arm: Digest,
    pub committed_prefix: Digest,
    pub world: Digest,
    pub renderer: Digest,
    pub run_namespace: Digest,
    pub release: Release,
    pub purpose: Purpose,
    pub unverified: BTreeSet<String>,
    pub reads: Taint,
}

/// No public constructor, world accessor or Debug. A report cannot request
/// arbitrary truth columns or change its input watermark.
pub struct AuthorizedTruthProjection<'a> {
    world: &'a TruthWorld,
    rule: &'a DisclosureRule,
    manifest: &'a ReportManifest,
    facts: &'a [Vec<u8>],
}

impl AuthorizedTruthProjection<'_> {
    pub fn facts(&self) -> &[Vec<u8>] {
        self.facts
    }
    pub fn scope(&self) -> Digest {
        self.manifest.scope
    }
    pub fn arm(&self) -> Digest {
        self.manifest.arm
    }
    pub fn committed_prefix(&self) -> Digest {
        self.manifest.committed_prefix
    }

    /// Each row already has its ordinary source framing, e.g. CSV newline.
    pub fn finish(self, rows: Vec<Vec<u8>>) -> Result<RenderedBatch, RenderError> {
        let digest = batch_digest(self.rule, self.manifest, &rows)?;
        Ok(RenderedBatch {
            rule: self.rule.clone(),
            manifest: self.manifest.clone(),
            digest,
            rows,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedBatch {
    rule: DisclosureRule,
    rows: Vec<Vec<u8>>,
    digest: Digest,
    manifest: ReportManifest,
}

impl RenderedBatch {
    pub fn digest(&self) -> Digest {
        self.digest
    }
    pub fn rule(&self) -> &DisclosureRule {
        &self.rule
    }
    pub fn manifest(&self) -> &ReportManifest {
        &self.manifest
    }
    pub fn rows(&self) -> &[Vec<u8>] {
        &self.rows
    }
    pub fn payload(&self) -> Vec<u8> {
        self.rows.concat()
    }
    pub fn origin(&self) -> SyntheticOrigin {
        SyntheticOrigin {
            world: self.manifest.world,
            renderer: RendererVersion(self.manifest.renderer),
            run_namespace: SealedRunNamespace(self.manifest.run_namespace),
        }
    }

    pub fn validate(&self) -> Result<(), RenderError> {
        self.rule.validate()?;
        if self.digest != batch_digest(&self.rule, &self.manifest, &self.rows)? {
            return Err(RenderError::OutOfScope);
        }
        Ok(())
    }
}

impl frr_core::lane::SyntheticReport for RenderedBatch {
    fn origin(&self) -> SyntheticOrigin {
        self.origin()
    }
    fn schema(&self) -> &SchemaVersion {
        &self.rule.schema
    }
    fn reads(&self) -> &Taint {
        &self.manifest.reads
    }
    fn payload(&self) -> Vec<u8> {
        self.payload()
    }
}

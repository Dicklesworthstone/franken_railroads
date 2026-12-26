//! Versioned forward observations of a committed world (BD-0065.3).
//!
//! The public file contains one canonical JSON object per line. The input
//! schemas are separate, even when two products describe the same movement.
//! A card pins a local instruction snapshot and a hand-computed discovery
//! example. Neither is an independently ingested filing (OPEN-GEN-2).
mod crossings;
mod filing;
mod inventory;
mod mapping;
mod service;
mod tonnage;

pub use service::SystemMonth;
pub use tonnage::{MassDistance, residual_ppm};

use super::*;
use crate::world::{Entities, Process, ProcessDraws};
use frr_core::key::{EntityKey, EntityKind, EntityKindRegistry, Sha256};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256 as Hasher};

type ResultOf<T> = Result<T, RenderError>;
type Rows = Vec<Value>;
const INVALID: RenderError = RenderError::OutOfScope;
const OPEN: &str =
    "OPEN-GEN-2: synthetic instruction or lag model awaiting independent filing parity";

/// Stable stream assignments. Adding a series does not renumber previous draws.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
#[repr(u16)]
pub enum Series {
    Puws = 1,
    Road = 2,
    Tonnage = 3,
    Service = 4,
    TrainMiles = 5,
    Tariffs = 6,
    Crossings = 7,
    Incidents = 8,
    Emissions = 9,
    Terrain = 10,
    Mapping = 11,
    StateGis = 12,
    Anchors = 13,
}

/// The snapshot records the source of the rule and the limits of the
/// analogue. Fixture bytes, test expectations and evaluator data never enter
/// an operator's authorized inputs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instructions {
    pub series: Series,
    pub source: SrcId,
    pub citation: String,
    pub input: String,
    pub support: ReportSupport,
    pub period: ReportingPeriodRule,
    pub publication: String,
    pub transform: String,
    pub masking: bool,
    pub parity_case: String,
    pub fixture_sha256: String,
}

impl Instructions {
    pub fn snapshot(&self) -> ResultOf<SnapshotId> {
        let bytes = serde_json::to_vec(self).map_err(|_| RenderError::UnpinnedRule)?;
        Ok(SnapshotId(Sha256(Hasher::digest(bytes).into())))
    }
}

/// Immutable catalogue. A caller can inspect the returned descriptions, but
/// registrations are always built from the embedded, versioned snapshot.
pub fn catalogue() -> ResultOf<Vec<Instructions>> {
    let data = include_str!("../../cards/operators/catalogue.json");
    let cards: Vec<Instructions> =
        serde_json::from_str(data).map_err(|_| RenderError::UnpinnedRule)?;
    let mut schemas = BTreeSet::new();
    if cards.len() != 13
        || cards.iter().enumerate().any(|(i, c)| {
            c.series as usize != i + 1
                || !schemas.insert(&c.input)
                || [&c.citation, &c.publication, &c.transform, &c.parity_case]
                    .iter()
                    .any(|s| s.is_empty())
                || c.fixture_sha256.len() != 64
                || !c
                    .fixture_sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
    {
        return Err(RenderError::UnpinnedRule);
    }
    Ok(cards)
}

/// The scheduler supplies the exact civil-to-scenario calendar and reader.
/// The rule, series and reporting process are selected together.
pub struct Schedule {
    pub regime: RegimeVersionId,
    pub scope: Digest,
    pub audience: AccessClass,
    pub releases: Vec<Release>,
    pub reads: Taint,
}

pub struct Forward {
    rule: DisclosureRule,
    series: Series,
    card: OperatorCard,
}

impl Forward {
    pub fn bind(series: Series, schedule: Schedule) -> ResultOf<Self> {
        let spec = catalogue()?
            .into_iter()
            .find(|c| c.series == series)
            .ok_or(RenderError::UnpinnedRule)?;
        let input_schema = SchemaId::new(&spec.input, 1).map_err(|_| RenderError::UnpinnedRule)?;
        let source_instructions = spec.snapshot()?;
        let pin = commitment("frr.forward/v1", (&spec, source_instructions))?;
        let source = spec.source;
        let rule = DisclosureRule {
            analogue_of: source.clone(),
            regime: schedule.regime,
            source_instructions,
            schema: SchemaVersion {
                source,
                major: 1,
                minor: 0,
            },
            operator: OperatorVersionId::from_digest(pin),
            audience: schedule.audience,
            support: spec.support,
            reporting_period: spec.period,
            release_and_revision: ReleaseRuleId::from_digest(commitment(
                "frr.release/v1",
                (&spec.publication, &schedule.releases),
            )?),
            aggregation: AggregationRuleId::from_digest(commitment(
                "frr.aggregation/v1",
                (pin, &spec.transform),
            )?),
            sampling_and_masking: spec
                .masking
                .then(|| DisclosureTransformId::from_digest(pin)),
        };
        rule.validate()?;
        let card = OperatorCard {
            input_schema,
            scope: schedule.scope,
            coverage: PrefixCoverage::Committed,
            precomputed: BTreeMap::new(),
            reduction: Reduction::LatestRows,
            process: 0x6500 + series as u16,
            releases: schedule.releases,
            reads: schedule.reads,
            unverified: BTreeSet::from([OPEN.into()]),
            parity: None,
            product: Product::Descriptive,
        };
        Ok(Self { rule, series, card })
    }

    pub fn card(&self) -> &OperatorCard {
        &self.card
    }

    /// Register the entire set at once. Keeping each adapter and card
    /// together prevents a caller from supplying an unrelated parity case.
    pub fn register(operators: Vec<Self>) -> ResultOf<DisclosureMirror> {
        DisclosureMirror::register(
            operators
                .into_iter()
                .map(|op| {
                    let card = op.card.clone();
                    (Box::new(op) as Box<dyn ObservationOperator>, card)
                })
                .collect(),
        )
    }
}

impl ObservationOperator for Forward {
    fn contract(&self) -> &DisclosureRule {
        &self.rule
    }

    fn bound_card(&self) -> Option<&OperatorCard> {
        Some(&self.card)
    }

    fn render(
        &self,
        input: AuthorizedTruthProjection<'_>,
        w: &ReportWindow,
        streams: &WorldStreams,
    ) -> ResultOf<RenderedBatch> {
        if input.manifest.purpose != Purpose::Discovery || !input.manifest.unverified.contains(OPEN)
        {
            return Err(unverified(OPEN));
        }
        if input.rule != &self.rule
            || input.scope() != self.card.scope
            || input.manifest.release.window != *w
        {
            return Err(INVALID);
        }
        let bytes = input.facts();
        let random = || Noise::new(streams, self.card.process, self.rule.operator.digest());
        let rows = match self.series {
            Series::Puws => filing::puws(decode(bytes)?)?,
            Series::Road => filing::road(decode(bytes)?)?,
            Series::Tonnage => tonnage::project(decode(bytes)?)?,
            Series::Service => service::performance(decode(bytes)?, w)?,
            Series::TrainMiles => service::mileage(decode(bytes)?)?,
            Series::Tariffs => filing::tariffs(decode(bytes)?, w)?,
            Series::Crossings => crossings::inventory(decode(bytes)?, w, &mut random()?)?,
            Series::Incidents => crossings::incidents(decode(bytes)?, &mut random()?)?,
            Series::Emissions => inventory::emissions(decode(bytes)?)?,
            Series::Terrain => mapping::terrain(decode(bytes)?)?,
            Series::Mapping => mapping::map(decode(bytes)?, &mut random()?)?,
            Series::StateGis => mapping::state(decode(bytes)?, &mut random()?)?,
            Series::Anchors => inventory::anchors(decode(bytes)?)?,
        };
        let encoded = rows
            .into_iter()
            .map(|row| {
                let mut out = serde_json::to_vec(&row).map_err(|_| INVALID)?;
                out.push(b'\n');
                Ok(out)
            })
            .collect::<ResultOf<_>>()?;
        input.finish(encoded)
    }
}

fn decode<T: DeserializeOwned>(bytes: &[Vec<u8>]) -> ResultOf<Vec<T>> {
    bytes
        .iter()
        .map(|b| serde_json::from_slice(b).map_err(|_| INVALID))
        .collect()
}

fn valid(condition: bool) -> ResultOf<()> {
    condition.then_some(()).ok_or(INVALID)
}

fn valid_day(day: u32) -> ResultOf<()> {
    let year = day / 10000;
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let limit = match day / 100 % 100 {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    valid((1000..=9999).contains(&year) && (1..=limit).contains(&(day % 100)))
}

fn add(sum: &mut u64, n: u64) -> ResultOf<()> {
    *sum = sum.checked_add(n).ok_or(INVALID)?;
    Ok(())
}

/// Report-boundary nearest integer, ties upwards for nonnegative quantities.
fn round(n: u128, d: u128) -> ResultOf<u64> {
    valid(d != 0)?;
    (n / d + u128::from(n % d >= d.div_ceil(2)))
        .try_into()
        .map_err(|_| INVALID)
}

fn miles_thousandths(mm: u64) -> ResultOf<u64> {
    round(u128::from(mm) * 1000, u128::from(crate::MILE_MM))
}

/// A stable row identity and a distinct channel for each effect make draws
/// independent of ordering, omissions and how many other rows were read.
struct Noise {
    draws: ProcessDraws,
    entities: Entities,
    kind: EntityKind,
    cache: BTreeMap<u64, EntityKey>,
}
impl Noise {
    fn new(streams: &WorldStreams, process: u16, pin: Digest) -> ResultOf<Self> {
        Ok(Self {
            draws: streams
                .draws(Process::Report(process))
                .map_err(|_| INVALID)?,
            entities: Entities::new(pin),
            kind: EntityKindRegistry::built_in()
                .and_then(|k| k.kind(1))
                .map_err(|_| INVALID)?,
            cache: BTreeMap::new(),
        })
    }
    fn word(&mut self, id: u64, channel: u64) -> ResultOf<u32> {
        let len = self.cache.len();
        let key = match self.cache.entry(id) {
            std::collections::btree_map::Entry::Occupied(e) => *e.get(),
            std::collections::btree_map::Entry::Vacant(e) => {
                let key = self
                    .entities
                    .mint(
                        u32::try_from(len).map_err(|_| INVALID)?,
                        self.kind,
                        Digest::hash(&id.to_be_bytes()),
                    )
                    .map_err(|_| INVALID)?;
                *e.insert(key)
            }
        };
        self.draws.word(key, channel).map_err(|_| INVALID)
    }
    fn chance(&mut self, id: u64, channel: u64, ppm: u32) -> ResultOf<bool> {
        valid(ppm <= 1_000_000)?;
        Ok(u64::from(self.word(id, channel)?) * 1_000_000 < (u64::from(ppm) << 32))
    }
    fn offset(&mut self, id: u64, channel: u64, limit: u32) -> ResultOf<i64> {
        let draw = u64::from(self.word(id, channel)?);
        let width = 2 * u64::from(limit) + 1;
        Ok(
            i64::try_from((u128::from(draw) * u128::from(width)) >> 32).map_err(|_| INVALID)?
                - i64::from(limit),
        )
    }
}

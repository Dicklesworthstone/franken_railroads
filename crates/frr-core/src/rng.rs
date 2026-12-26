//! Addressed stochastic draws and integer quantile interpolation (BD-0015).
//!
//! A draw depends only on its comparison seed, registered stream, stable entity
//! serial and entity-owned ordinal. No arena handle or consumption cursor enters
//! the address. The registry is supplied explicitly and remains immutable.
//!
//! The plan's infallible, registry-free draw sketch is refined here: both
//! [pack] and [draw_u32] accept a checked registry and return typed refusals.
//! This makes unknown streams and wrong key kinds observable without ambient
//! state or panics. Repeating an address replays that logical draw;
//! [draw_distinct] rejects address reuse within a batch of distinct requests.

pub mod philox;

use crate::{
    digest::Digest,
    ids::CardRef,
    key::{EntityKey, EntityKind, EntityKindRegistry},
};
use core::fmt;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const STREAMS_TOML: &str = include_str!("../../../registries/frr-streams.toml");
pub const COUNTER_LAYOUT: &str = "stream32-serial48-ordinal48/v1";
pub const WORLD_KEY_ORDER: &str = "low32-high32/v1";
pub const U32_EXTRACTION: &str = "philox4x32-10-word0/v1";

macro_rules! registry_id {
    ($name:ident, $raw:ty) => {
        #[repr(transparent)]
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name($raw);
        impl $name {
            /// A numeric name, not evidence of registry admission.
            pub const fn new(value: $raw) -> Self {
                Self(value)
            }
            pub const fn get(self) -> $raw {
                self.0
            }
        }
    };
}
registry_id!(StreamId, u32);
registry_id!(OrdinalLawId, u16);
registry_id!(QuantizerId, u16);

impl QuantizerId {
    /// 4097 knots, 12 interval bits, 20 fraction bits, floor interpolation.
    pub const LINEAR_4097_FLOOR: Self = Self(1);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DrawKey {
    /// Stochastic comparison namespace/seed, not the simulation's WorldId.
    pub world: u64,
    pub stream: StreamId,
    pub entity: EntityKey,
    pub ordinal: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageUnit {
    OperatingHours,
    CarMiles,
    Mgt,
    Days,
    /// One addressed placement choice while constructing synthetic network topology.
    TopologyPlacement,
    /// One addressed selection from a train's exogenous operating setup rows.
    OperatingSetup,
    /// Scaled exposure on the named condition card, per installation and recurrence.
    ConditionDamage,
    /// One inbound inspection per train visit to a specific yard (§17.3).
    YardInspection,
    /// A hump placement or a flat-yard cut under its pinned service table.
    YardSort,
    /// An assembly, rehandle or securement job in the trim pool.
    YardTrim,
    /// An inspection of an outbound consist on an air-test server.
    YardAirTest,
    /// One physical spot or pull attempt for a car in a dated service window.
    YardIndustry,
}

/// Payload-free Gauge colour tag. A tag does not establish the card's evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColourTag {
    Verified,
    Validated,
    Estimated,
    Unrated,
}

/// A code-defined stream descriptor; admission also needs meaning and ordinal law.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamSpec {
    pub id: StreamId,
    pub meaning: &'static str,
    pub keyed_by: EntityKind,
    pub exogenous: bool,
    pub unit: UsageUnit,
    pub card: CardRef,
    pub colour: ColourTag,
    pub beyond_card: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreamMeaning {
    pub draws: String,
    pub consumer: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct StreamNamespace(pub u32);

/// Offline range description in integer milli-units; online draws use admitted
/// quantile tables, so this type does not invoke a platform distribution library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RangeSpec {
    Uniform { lo: i64, hi: i64 },
    LogUniform { lo: i64, hi: i64 },
    Discrete(Vec<i64>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawFault {
    UnregisteredStream,
    OrdinalOutOfRange,
    KeyMismatch,
    /// Defensive arithmetic refusal; unreachable for an admitted i64 table.
    ArithmeticOverflow,
}

impl fmt::Display for DrawFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnregisteredStream => "unregistered stochastic stream",
            Self::OrdinalOutOfRange => "stochastic serial or ordinal exceeds 48 bits",
            Self::KeyMismatch => "stochastic address has the wrong kind or aliases another request",
            Self::ArithmeticOverflow => "integer quantile arithmetic overflow",
        })
    }
}
impl std::error::Error for DrawFault {}

pub trait DrawSource {
    fn u32_at(&self, at: &DrawKey) -> Result<u32, DrawFault>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryFault {
    Parse(String),
    Version(u32),
    UnsupportedProfile,
    DuplicateStream(StreamId),
    DuplicateMeaning,
    DuplicateOrdinalLaw(OrdinalLawId),
    UnregisteredOrdinalLaw(OrdinalLawId),
    UnregisteredEntityKind(u8),
    EmptyMeaning,
}
impl fmt::Display for RegistryFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "stochastic stream registry: {self:?}")
    }
}
impl std::error::Error for RegistryFault {}

/// Registry-resolved metadata. Card references and colour tags are retained;
/// resolving a stream does not verify a model card's empirical adequacy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedStream {
    id: StreamId,
    meaning: StreamMeaning,
    entity_kind: EntityKind,
    ordinal_law: OrdinalLawId,
    quantiles: Option<Digest>,
    description: String,
    exogenous: bool,
    unit: UsageUnit,
    card: CardRef,
    colour: ColourTag,
    beyond_card: bool,
}

impl ResolvedStream {
    pub fn from_spec(
        spec: StreamSpec,
        meaning: StreamMeaning,
        ordinal_law: OrdinalLawId,
        quantiles: Option<Digest>,
    ) -> Result<Self, RegistryFault> {
        let stream = Self {
            id: spec.id,
            meaning,
            entity_kind: spec.keyed_by,
            ordinal_law,
            quantiles,
            description: spec.meaning.into(),
            exogenous: spec.exogenous,
            unit: spec.unit,
            card: spec.card,
            colour: spec.colour,
            beyond_card: spec.beyond_card,
        };
        stream.validate_meaning()?;
        Ok(stream)
    }

    fn validate_meaning(&self) -> Result<(), RegistryFault> {
        if [
            &self.description,
            &self.meaning.draws,
            &self.meaning.consumer,
        ]
        .into_iter()
        .any(|s| s.is_empty() || s.trim() != s)
        {
            return Err(RegistryFault::EmptyMeaning);
        }
        Ok(())
    }

    pub const fn id(&self) -> StreamId {
        self.id
    }
    pub fn meaning(&self) -> &StreamMeaning {
        &self.meaning
    }
    pub const fn entity_kind(&self) -> EntityKind {
        self.entity_kind
    }
    pub const fn ordinal_law(&self) -> OrdinalLawId {
        self.ordinal_law
    }
    pub const fn quantiles(&self) -> Option<Digest> {
        self.quantiles
    }
    pub fn description(&self) -> &str {
        &self.description
    }
    pub const fn exogenous(&self) -> bool {
        self.exogenous
    }
    pub const fn unit(&self) -> UsageUnit {
        self.unit
    }
    pub const fn card(&self) -> CardRef {
        self.card
    }
    pub const fn colour(&self) -> ColourTag {
        self.colour
    }
    pub const fn beyond_card(&self) -> bool {
        self.beyond_card
    }

    /// Bind a loaded table to the digest named by this stream.
    pub fn check_quantiles(&self, table: &IntQuantileTable) -> Result<(), QuantileFault> {
        if self.quantiles == Some(table.content()) {
            Ok(())
        } else {
            Err(QuantileFault::StreamTableMismatch)
        }
    }
}

/// A checked, immutable registry. Neither construction nor draws read the host.
/// Registry admission preserves card metadata; card evidence is resolved by Gauge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamRegistry {
    streams: BTreeMap<StreamId, ResolvedStream>,
    ordinal_laws: BTreeMap<OrdinalLawId, String>,
}

impl StreamRegistry {
    pub fn new(
        kinds: &EntityKindRegistry,
        ordinal_laws: impl IntoIterator<Item = (OrdinalLawId, String)>,
        streams: impl IntoIterator<Item = ResolvedStream>,
    ) -> Result<Self, RegistryFault> {
        let mut laws = BTreeMap::new();
        for (id, meaning) in ordinal_laws {
            if meaning.is_empty() || meaning.trim() != meaning {
                return Err(RegistryFault::EmptyMeaning);
            }
            if laws.insert(id, meaning).is_some() {
                return Err(RegistryFault::DuplicateOrdinalLaw(id));
            }
        }
        let mut admitted = BTreeMap::new();
        let mut meanings = BTreeSet::new();
        for stream in streams {
            stream.validate_meaning()?;
            if kinds.record(stream.entity_kind.code()).is_none() {
                return Err(RegistryFault::UnregisteredEntityKind(
                    stream.entity_kind.code(),
                ));
            }
            if !laws.contains_key(&stream.ordinal_law) {
                return Err(RegistryFault::UnregisteredOrdinalLaw(stream.ordinal_law));
            }
            if admitted.contains_key(&stream.id) {
                return Err(RegistryFault::DuplicateStream(stream.id));
            }
            if !meanings.insert((
                stream.entity_kind,
                stream.ordinal_law,
                stream.meaning.draws.clone(),
                stream.meaning.consumer.clone(),
            )) {
                return Err(RegistryFault::DuplicateMeaning);
            }
            admitted.insert(stream.id, stream);
        }
        Ok(Self {
            streams: admitted,
            ordinal_laws: laws,
        })
    }

    pub fn from_toml(input: &str, kinds: &EntityKindRegistry) -> Result<Self, RegistryFault> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Quantizer {
            id: u16,
            name: String,
            knots: u32,
            interval_bits: u8,
            fraction_bits: u8,
            rounding: String,
            upper_endpoint: String,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Law {
            id: OrdinalLawId,
            meaning: String,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Row {
            id: StreamId,
            meaning: String,
            draws: String,
            consumer: String,
            keyed_by: u8,
            exogenous: bool,
            unit: UsageUnit,
            card: CardRef,
            colour: ColourTag,
            beyond_card: bool,
            ordinal_law: OrdinalLawId,
            quantiles: Option<Digest>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct File {
            schema_version: u32,
            counter_layout: String,
            world_key_order: String,
            u32_extraction: String,
            quantizer: Quantizer,
            ordinal_law: Vec<Law>,
            stream: Vec<Row>,
        }
        let file: File = toml::from_str(input).map_err(|e| RegistryFault::Parse(e.to_string()))?;
        if file.schema_version != 1 {
            return Err(RegistryFault::Version(file.schema_version));
        }
        let q = file.quantizer;
        if file.counter_layout != COUNTER_LAYOUT
            || file.world_key_order != WORLD_KEY_ORDER
            || file.u32_extraction != U32_EXTRACTION
            || q.id != QuantizerId::LINEAR_4097_FLOOR.get()
            || q.name != "linear-4097-floor/v1"
            || q.knots != 4097
            || q.interval_bits != 12
            || q.fraction_bits != 20
            || q.rounding != "floor"
            || q.upper_endpoint != "exclusive-unless-plateau"
        {
            return Err(RegistryFault::UnsupportedProfile);
        }
        let mut streams = Vec::with_capacity(file.stream.len());
        for row in file.stream {
            let entity_kind = kinds
                .kind(row.keyed_by)
                .map_err(|_| RegistryFault::UnregisteredEntityKind(row.keyed_by))?;
            streams.push(ResolvedStream {
                id: row.id,
                meaning: StreamMeaning {
                    draws: row.draws,
                    consumer: row.consumer,
                },
                entity_kind,
                ordinal_law: row.ordinal_law,
                quantiles: row.quantiles,
                description: row.meaning,
                exogenous: row.exogenous,
                unit: row.unit,
                card: row.card,
                colour: row.colour,
                beyond_card: row.beyond_card,
            });
        }
        Self::new(
            kinds,
            file.ordinal_law
                .into_iter()
                .map(|law| (law.id, law.meaning)),
            streams,
        )
    }

    pub fn resolve(&self, id: StreamId) -> Result<&ResolvedStream, DrawFault> {
        self.streams.get(&id).ok_or(DrawFault::UnregisteredStream)
    }

    pub fn streams(&self) -> impl Iterator<Item = &ResolvedStream> {
        self.streams.values()
    }
    pub fn ordinal_law(&self, id: OrdinalLawId) -> Option<&str> {
        self.ordinal_laws.get(&id).map(String::as_str)
    }

    pub fn pack(&self, at: &DrawKey) -> Result<([u32; 4], [u32; 2]), DrawFault> {
        let stream = self.resolve(at.stream)?;
        if at.entity.kind() != stream.entity_kind {
            return Err(DrawFault::KeyMismatch);
        }
        let serial = at.entity.serial();
        if serial > EntityKey::MAX_SERIAL || at.ordinal > EntityKey::MAX_SERIAL {
            return Err(DrawFault::OrdinalOutOfRange);
        }
        #[cfg(feature = "mut-rng-pack-truncate-serial")]
        let serial_hi = {
            let hi = (serial >> 32) as u32;
            if hi != 0 {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-rng-pack-truncate-serial (dropping high 16 bits {hi:#06x} of serial {serial:#014x})"
                );
            }
            0u32
        };
        #[cfg(not(feature = "mut-rng-pack-truncate-serial"))]
        let serial_hi = (serial >> 32) as u32;

        #[cfg(feature = "mut-rng-pack-drop-ordinal-high")]
        let ordinal_hi = {
            let hi = (at.ordinal >> 32) as u32;
            if hi != 0 {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-rng-pack-drop-ordinal-high (dropping high 16 bits {hi:#06x} of ordinal {:#014x})",
                    at.ordinal
                );
            }
            0u32
        };
        #[cfg(not(feature = "mut-rng-pack-drop-ordinal-high"))]
        let ordinal_hi = (at.ordinal >> 32) as u32;

        Ok((
            [
                at.stream.get(),
                serial as u32,
                serial_hi | (ordinal_hi << 16),
                at.ordinal as u32,
            ],
            [at.world as u32, (at.world >> 32) as u32],
        ))
    }

    pub fn draw_u32(&self, at: &DrawKey) -> Result<u32, DrawFault> {
        draw_u32(at, self)
    }
}

impl DrawSource for StreamRegistry {
    fn u32_at(&self, at: &DrawKey) -> Result<u32, DrawFault> {
        self.draw_u32(at)
    }
}

/// Checked full 48-bit serial/ordinal packing with an explicit registry.
pub fn pack(at: &DrawKey, registry: &StreamRegistry) -> Result<([u32; 4], [u32; 2]), DrawFault> {
    registry.pack(at)
}

/// Stateless word-zero extraction under the registry's pinned layout.
pub fn draw_u32(at: &DrawKey, registry: &StreamRegistry) -> Result<u32, DrawFault> {
    let (counter, key) = registry.pack(at)?;
    Ok(philox::philox4x32_10(counter, key)[0])
}

/// Evaluate a batch declared to contain distinct logical requests. Validate all
/// addresses before invoking the source, preserve request order, and never use a
/// drawn value for identity or deduplication. A source can be a checked registry
/// or another implementation of the same deterministic contract.
pub fn draw_distinct<S: DrawSource + ?Sized>(
    registry: &StreamRegistry,
    source: &S,
    requests: &[DrawKey],
) -> Result<Vec<u32>, DrawFault> {
    let mut addresses = BTreeSet::new();
    for request in requests {
        if !addresses.insert(registry.pack(request)?) {
            return Err(DrawFault::KeyMismatch);
        }
    }
    #[cfg(feature = "mut-rng-value-keyed-cache")]
    {
        let mut seen_values = BTreeSet::new();
        let mut out = Vec::with_capacity(requests.len());
        for request in requests {
            let value = source.u32_at(request)?;
            if !seen_values.insert(value) {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-rng-value-keyed-cache (merged duplicate drawn value {value:#010x} across distinct addresses)"
                );
                continue;
            }
            out.push(value);
        }
        Ok(out)
    }
    #[cfg(not(feature = "mut-rng-value-keyed-cache"))]
    {
        requests
            .iter()
            .map(|request| source.u32_at(request))
            .collect()
    }
}

pub const QUANTILE_KNOTS: usize = 4097;
const QUANTILE_DOMAIN: &[u8] = b"frr-int-quantiles\0\x01";
const QUANTILE_HEADER: usize = QUANTILE_DOMAIN.len() + 2 + 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuantileFault {
    UnknownQuantizer(QuantizerId),
    Length { expected: usize, actual: usize },
    NonMonotone { index: usize },
    DigestMismatch { expected: Digest, actual: Digest },
    InvalidEncoding,
    StreamTableMismatch,
}
impl fmt::Display for QuantileFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "integer quantile table: {self:?}")
    }
}
impl std::error::Error for QuantileFault {}

/// A content-checked integer inverse CDF. Construction validates the law and
/// knots once. The 12/20 split truncates each interval fraction below one; a
/// strictly increasing table excludes its final endpoint, while a plateau may
/// return that same value. Tail adequacy belongs to the owning model card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntQuantileTable {
    values: Box<[i64]>,
    interpolation: QuantizerId,
    content: Digest,
}

impl IntQuantileTable {
    pub fn new(
        values: Box<[i64]>,
        interpolation: QuantizerId,
        expected: Digest,
    ) -> Result<Self, QuantileFault> {
        let actual = Self::content_digest(&values, interpolation)?;
        if actual != expected {
            return Err(QuantileFault::DigestMismatch { expected, actual });
        }
        Ok(Self {
            values,
            interpolation,
            content: actual,
        })
    }

    fn validate(values: &[i64], interpolation: QuantizerId) -> Result<(), QuantileFault> {
        if interpolation != QuantizerId::LINEAR_4097_FLOOR {
            return Err(QuantileFault::UnknownQuantizer(interpolation));
        }
        if values.len() != QUANTILE_KNOTS {
            return Err(QuantileFault::Length {
                expected: QUANTILE_KNOTS,
                actual: values.len(),
            });
        }
        if let Some(index) = values.windows(2).position(|pair| pair[0] > pair[1]) {
            return Err(QuantileFault::NonMonotone { index: index + 1 });
        }
        Ok(())
    }

    fn encode(values: &[i64], interpolation: QuantizerId) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(QUANTILE_HEADER + values.len() * 8);
        bytes.extend_from_slice(QUANTILE_DOMAIN);
        bytes.extend_from_slice(&interpolation.get().to_be_bytes());
        bytes.extend_from_slice(&(QUANTILE_KNOTS as u32).to_be_bytes());
        for value in values {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        bytes
    }

    /// Digest for an offline producer; validation precedes hashing. Canonical
    /// bytes are domain+version, quantizer u16 BE, count u32 BE, then i64 BE knots.
    pub fn content_digest(
        values: &[i64],
        interpolation: QuantizerId,
    ) -> Result<Digest, QuantileFault> {
        Self::validate(values, interpolation)?;
        Ok(Digest::hash(&Self::encode(values, interpolation)))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        Self::encode(&self.values, self.interpolation)
    }

    pub fn from_bytes(bytes: &[u8], expected: Digest) -> Result<Self, QuantileFault> {
        let expected_len = QUANTILE_HEADER + QUANTILE_KNOTS * 8;
        if bytes.len() != expected_len {
            return Err(QuantileFault::Length {
                expected: expected_len,
                actual: bytes.len(),
            });
        }
        if !bytes.starts_with(QUANTILE_DOMAIN) {
            return Err(QuantileFault::InvalidEncoding);
        }
        let law = QUANTILE_DOMAIN.len();
        let interpolation = QuantizerId::new(u16::from_be_bytes([bytes[law], bytes[law + 1]]));
        if bytes[law + 2..QUANTILE_HEADER] != (QUANTILE_KNOTS as u32).to_be_bytes() {
            return Err(QuantileFault::InvalidEncoding);
        }
        let values = bytes[QUANTILE_HEADER..]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|chunk| i64::from_be_bytes(*chunk))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self::new(values, interpolation, expected)
    }

    pub fn values(&self) -> &[i64] {
        &self.values
    }
    pub const fn interpolation(&self) -> QuantizerId {
        self.interpolation
    }
    pub const fn content(&self) -> Digest {
        self.content
    }

    pub fn sample(&self, u: u32) -> Result<i64, DrawFault> {
        #[cfg(feature = "mut-rng-quantile-off-by-one")]
        let index = {
            let shifted = (u >> 21) as usize;
            let expected = (u >> 20) as usize;
            if shifted != expected {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-rng-quantile-off-by-one (u={u:#010x} indexed {shifted} instead of {expected})"
                );
            }
            shifted
        };
        #[cfg(not(feature = "mut-rng-quantile-off-by-one"))]
        let index = (u >> 20) as usize;
        let fraction = i128::from(u & 0x000f_ffff);
        let lo = i128::from(self.values[index]);
        let hi = i128::from(self.values[index + 1]);
        let delta = hi.checked_sub(lo).ok_or(DrawFault::ArithmeticOverflow)?;
        let scaled = delta
            .checked_mul(fraction)
            .ok_or(DrawFault::ArithmeticOverflow)?;
        let sample = lo
            .checked_add(scaled >> 20)
            .ok_or(DrawFault::ArithmeticOverflow)?;
        i64::try_from(sample).map_err(|_| DrawFault::ArithmeticOverflow)
    }
}

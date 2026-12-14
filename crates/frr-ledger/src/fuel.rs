//! Synthetic USD fuel stock and consumption from committed quantity facts.
//!
//! Purchases open supplier payables. Refuelling preserves the original lot and
//! its cumulative floor allocation; consumption expenses stock and moves no
//! cash. The caller authenticates physical facts and resolves book cutoffs.
//! This module neither models locomotive motion nor certifies statutory books.
//!
//! Inputs may be permuted or contain exact retries. Only facts committed by the
//! requested horizon are folded. Each consumption interval must end at its
//! committing event and may not overlap another interval for that locomotive.
//! A missing price, attribution or period split remains a scoped gap.

use crate::Recognition;
use frr_core::{
    ContentHash,
    key::{EntityKey, EventKey},
    time::Tick,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum FuelLocation {
    Pad(u32),
    Locomotive(EntityKey),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum FuelSite {
    Yard(u32),
    Terminal(u32),
    OnLine(u32),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningLot {
    pub id: String,
    pub location: FuelLocation,
    pub millilitres: u64,
    pub total_cents: Option<u64>,
    /// Original acquisition order, at or before the scenario opening.
    pub acquired_by: EventKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupplyPrice {
    pub receipt: String,
    pub supplier: String,
    /// Whole delivered lot basis, not a per-burn or averaged price.
    pub total_cents: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostCentreRule {
    pub site: FuelSite,
    pub cost_centre: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FuelContext {
    pub opening_at: Tick,
    /// The caller's complete stock-location registry for this firm.
    pub locations: Vec<FuelLocation>,
    /// Strictly increasing inclusive book-period ends, resolved by the caller.
    pub period_ends: Vec<Tick>,
    pub cost_centres: Vec<CostCentreRule>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FuelFact {
    Acquired {
        id: String,
        pad: u32,
        millilitres: u64,
        committed_by: EventKey,
    },
    Refuelled {
        id: String,
        pad: u32,
        locomotive: EntityKey,
        millilitres: u64,
        committed_by: EventKey,
    },
    Consumed {
        locomotive: EntityKey,
        train: Option<EntityKey>,
        site: FuelSite,
        from: Tick,
        to: Tick,
        /// A short metered interval may genuinely quantize to zero.
        millilitres: u64,
        committed_by: EventKey,
    },
}

impl FuelFact {
    pub fn committed_by(&self) -> EventKey {
        match *self {
            Self::Acquired { committed_by, .. }
            | Self::Refuelled { committed_by, .. }
            | Self::Consumed { committed_by, .. } => committed_by,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum FuelLotId {
    Opening(String),
    Acquisition(String),
}

/// A complete amount is absent when any contributing basis is unknown or the
/// sum exceeds signed management cents. The known subtotal is retained; only
/// an overflow of that subtotal makes known_cents absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FuelValue {
    pub millilitres: u64,
    pub known_cents: Option<i64>,
    pub total_cents: Option<i64>,
}

impl Default for FuelValue {
    fn default() -> Self {
        Self {
            millilitres: 0,
            known_cents: Some(0),
            total_cents: Some(0),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelFragment {
    pub lot: FuelLotId,
    pub acquired_by: EventKey,
    pub originating_pad: Option<u32>,
    /// Half-open offsets in the original lot, never reset by a transfer.
    pub from_ml: u64,
    pub to_ml: u64,
    pub cents: Option<i64>,
    pub basis_known: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelAcquisition {
    pub id: String,
    pub pad: u32,
    pub supplier: Option<String>,
    pub committed_by: EventKey,
    pub value: FuelValue,
    pub leg: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelTransfer {
    pub id: String,
    pub pad: u32,
    pub locomotive: EntityKey,
    pub committed_by: EventKey,
    pub fragments: Vec<FuelFragment>,
    pub value: FuelValue,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum FuelAttribution {
    Train(EntityKey),
    CostCentre(String),
}

/// The first period has no lower bound, and the last may have no upper bound.
/// Intervals ending exactly on through belong to that period; intervals starting
/// there and ending later belong to the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct FuelPeriod {
    pub after: Option<Tick>,
    pub through: Option<Tick>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelIssue {
    /// Hash of the consuming locomotive and its exact committing event key.
    pub id: ContentHash,
    pub locomotive: EntityKey,
    pub train: Option<EntityKey>,
    pub site: FuelSite,
    pub from: Tick,
    pub to: Tick,
    pub committed_by: EventKey,
    pub attribution: Option<FuelAttribution>,
    /// None means an unresolved straddle, not a guessed period.
    pub period: Option<FuelPeriod>,
    pub fragments: Vec<FuelFragment>,
    pub value: FuelValue,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelGroup {
    pub attribution: FuelAttribution,
    pub originating_pad: Option<u32>,
    pub period: FuelPeriod,
    pub value: FuelValue,
    /// BLAKE3 of sorted, canonical priced fragment lines, not a claimed MMR.
    pub lines_digest: ContentHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelHolding {
    pub location: FuelLocation,
    pub fragment: FuelFragment,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelStock {
    pub location: FuelLocation,
    pub value: FuelValue,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct FuelTotals {
    pub opening: FuelValue,
    pub acquired: FuelValue,
    pub consumed: FuelValue,
    pub closing: FuelValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FuelGapKind {
    MissingPrice,
    MissingBasis,
    Attribution,
    MonthSplit,
    Overflow,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct FuelGap {
    /// Stable occurrence, location or total whose value is incomplete.
    pub source: String,
    pub kind: FuelGapKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FuelFold {
    pub as_of: Tick,
    pub acquisitions: Vec<FuelAcquisition>,
    /// Supplier payables only; opening stock, transfers and burns create none.
    pub payables: Vec<Recognition>,
    pub transfers: Vec<FuelTransfer>,
    pub issues: Vec<FuelIssue>,
    pub groups: Vec<FuelGroup>,
    pub closing_lots: Vec<FuelHolding>,
    pub stocks: Vec<FuelStock>,
    pub totals: FuelTotals,
    pub gaps: Vec<FuelGap>,
    pub complete: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FuelError {
    InvalidInput {
        source: String,
        reason: &'static str,
    },
    UnknownLocation(FuelLocation),
    ConflictingIdentity(String),
    ConflictingEvent(EventKey),
    OverlappingConsumption {
        locomotive: EntityKey,
        event: EventKey,
    },
    Overdraw {
        location: FuelLocation,
        requested_ml: u64,
        available_ml: u64,
        event: EventKey,
    },
    PostdatedStock {
        locomotive: EntityKey,
        event: EventKey,
    },
    QuantityOverflow,
}

impl std::fmt::Display for FuelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "synthetic fuel inventory: {self:?}")
    }
}

impl std::error::Error for FuelError {}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum FactId {
    Acquisition(String),
    Refuel(String),
    Consumption(EntityKey, EventKey),
}

fn fact_id(fact: &FuelFact) -> FactId {
    match fact {
        FuelFact::Acquired { id, .. } => FactId::Acquisition(id.clone()),
        FuelFact::Refuelled { id, .. } => FactId::Refuel(id.clone()),
        FuelFact::Consumed {
            locomotive,
            committed_by,
            ..
        } => FactId::Consumption(*locomotive, *committed_by),
    }
}

fn invalid(source: impl Into<String>, reason: &'static str) -> FuelError {
    FuelError::InvalidInput {
        source: source.into(),
        reason,
    }
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
}

fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 256
        && label.trim() == label
        && !label.chars().any(char::is_control)
}

fn valid_location(location: FuelLocation) -> bool {
    match location {
        FuelLocation::Pad(id) => id > 0,
        FuelLocation::Locomotive(key) => key.kind().code() == 7 && key.serial() > 0,
    }
}

fn valid_site(site: FuelSite) -> bool {
    match site {
        FuelSite::Yard(id) | FuelSite::Terminal(id) | FuelSite::OnLine(id) => id > 0,
    }
}

fn location_name(location: FuelLocation) -> String {
    match location {
        FuelLocation::Pad(id) => format!("stock:pad:{id}"),
        FuelLocation::Locomotive(key) => format!("stock:locomotive:{}", key.serial()),
    }
}

fn gap(gaps: &mut BTreeSet<FuelGap>, source: &str, kind: FuelGapKind) {
    gaps.insert(FuelGap {
        source: source.into(),
        kind,
    });
}

fn issue_id(locomotive: EntityKey, event: EventKey) -> ContentHash {
    let mut bytes = b"frr.ledger/fuel-issue/v1\0".to_vec();
    bytes.extend_from_slice(&locomotive.to_bytes());
    bytes.extend_from_slice(&event.to_bytes());
    ContentHash::hash(&bytes)
}

fn value(ml: u64, cents: Option<u64>, source: &str, gaps: &mut BTreeSet<FuelGap>) -> FuelValue {
    let amount = cents.and_then(|c| i64::try_from(c).ok());
    if cents.is_some() && amount.is_none() {
        gap(gaps, source, FuelGapKind::Overflow);
    }
    FuelValue {
        millilitres: ml,
        known_cents: if cents.is_some() { amount } else { Some(0) },
        total_cents: amount,
    }
}

fn add_value(
    sum: &mut FuelValue,
    part: FuelValue,
    source: &str,
    gaps: &mut BTreeSet<FuelGap>,
) -> Result<(), FuelError> {
    sum.millilitres = sum
        .millilitres
        .checked_add(part.millilitres)
        .ok_or(FuelError::QuantityOverflow)?;
    sum.known_cents = match (sum.known_cents, part.known_cents) {
        (Some(a), Some(b)) => {
            let total = a.checked_add(b);
            if total.is_none() {
                gap(gaps, source, FuelGapKind::Overflow);
            }
            total
        }
        _ => None,
    };
    sum.total_cents = match (sum.total_cents, part.total_cents) {
        (Some(a), Some(b)) => {
            let total = a.checked_add(b);
            if total.is_none() {
                gap(gaps, source, FuelGapKind::Overflow);
            }
            total
        }
        _ => None,
    };
    Ok(())
}

#[derive(Clone)]
struct Lot {
    id: FuelLotId,
    acquired_by: EventKey,
    originating_pad: Option<u32>,
    quantity: u64,
    basis: Option<u64>,
}

#[derive(Clone)]
struct Piece {
    lot: usize,
    from: u64,
    to: u64,
    available_at: Tick,
}

struct Book {
    lots: Vec<Lot>,
    locations: BTreeMap<FuelLocation, Vec<Piece>>,
}

impl Book {
    fn add_lot(&mut self, location: FuelLocation, lot: Lot, at: Tick) -> Result<(), FuelError> {
        let pieces = self
            .locations
            .get_mut(&location)
            .ok_or(FuelError::UnknownLocation(location))?;
        pieces.push(Piece {
            lot: self.lots.len(),
            from: 0,
            to: lot.quantity,
            available_at: at,
        });
        self.lots.push(lot);
        Ok(())
    }

    fn take(
        &mut self,
        location: FuelLocation,
        quantity: u64,
        event: EventKey,
        consumed_from: Option<Tick>,
    ) -> Result<Vec<Piece>, FuelError> {
        let pieces = self
            .locations
            .get_mut(&location)
            .ok_or(FuelError::UnknownLocation(location))?;
        pieces.sort_by_key(|p| (self.lots[p.lot].acquired_by, &self.lots[p.lot].id, p.from));
        let mut available = 0u64;
        let mut eligible = 0u64;
        for piece in pieces.iter() {
            let quantity = piece.to - piece.from;
            available = available
                .checked_add(quantity)
                .ok_or(FuelError::QuantityOverflow)?;
            if consumed_from.is_none_or(|from| piece.available_at <= from) {
                eligible = eligible
                    .checked_add(quantity)
                    .ok_or(FuelError::QuantityOverflow)?;
            }
        }
        if available < quantity {
            return Err(FuelError::Overdraw {
                location,
                requested_ml: quantity,
                available_ml: available,
                event,
            });
        }
        if eligible < quantity {
            let FuelLocation::Locomotive(locomotive) = location else {
                return Err(invalid(
                    "consumption",
                    "consumption location is not a locomotive",
                ));
            };
            return Err(FuelError::PostdatedStock { locomotive, event });
        }
        let mut left = quantity;
        let mut taken = Vec::new();
        for piece in pieces.iter_mut() {
            if left == 0 {
                break;
            }
            if consumed_from.is_some_and(|from| piece.available_at > from) {
                continue;
            }
            let count = left.min(piece.to - piece.from);
            taken.push(Piece {
                to: piece.from + count,
                ..piece.clone()
            });
            piece.from += count;
            left -= count;
        }
        pieces.retain(|piece| piece.from < piece.to);
        Ok(taken)
    }

    fn describe(
        &self,
        pieces: &[Piece],
        source: &str,
        gaps: &mut BTreeSet<FuelGap>,
    ) -> Result<(Vec<FuelFragment>, FuelValue), FuelError> {
        let mut fragments = Vec::new();
        let mut total = FuelValue::default();
        for piece in pieces {
            let lot = &self.lots[piece.lot];
            let cents = match lot.basis {
                Some(basis) => {
                    let denominator = u128::from(lot.quantity);
                    u128::from(basis)
                        .checked_mul(u128::from(piece.to))
                        .map(|n| n / denominator)
                        .zip(
                            u128::from(basis)
                                .checked_mul(u128::from(piece.from))
                                .map(|n| n / denominator),
                        )
                        .and_then(|(end, start)| end.checked_sub(start))
                        .and_then(|n| u64::try_from(n).ok())
                }
                None => {
                    gap(gaps, source, FuelGapKind::MissingBasis);
                    None
                }
            };
            let mut part = value(piece.to - piece.from, cents, source, gaps);
            if lot.basis.is_some() && cents.is_none() {
                gap(gaps, source, FuelGapKind::Overflow);
                part.known_cents = None;
            }
            add_value(&mut total, part, source, gaps)?;
            fragments.push(FuelFragment {
                lot: lot.id.clone(),
                acquired_by: lot.acquired_by,
                originating_pad: lot.originating_pad,
                from_ml: piece.from,
                to_ml: piece.to,
                cents: part.total_cents,
                basis_known: lot.basis.is_some(),
            });
        }
        Ok((fragments, total))
    }
}

fn period_for(from: Tick, to: Tick, ends: &[Tick]) -> Option<FuelPeriod> {
    if ends.iter().any(|cut| from < *cut && *cut < to) {
        return None;
    }
    let index = ends.partition_point(|cut| *cut < to);
    Some(FuelPeriod {
        after: index.checked_sub(1).map(|i| ends[i]),
        through: ends.get(index).copied(),
    })
}

fn put_text(bytes: &mut Vec<u8>, value: &str) {
    bytes.extend_from_slice(&(value.len() as u64).to_be_bytes());
    bytes.extend_from_slice(value.as_bytes());
}

fn fragment_line(issue: &FuelIssue, fragment: &FuelFragment) -> Vec<u8> {
    let mut bytes = b"frr.ledger/fuel-priced-fragment/v1\0".to_vec();
    bytes.extend_from_slice(issue.id.as_bytes());
    bytes.extend_from_slice(&issue.locomotive.to_bytes());
    bytes.extend_from_slice(&issue.committed_by.to_bytes());
    bytes.extend_from_slice(&issue.from.get().to_be_bytes());
    bytes.extend_from_slice(&issue.to.get().to_be_bytes());
    match &issue.attribution {
        Some(FuelAttribution::Train(key)) => {
            bytes.push(1);
            bytes.extend_from_slice(&key.to_bytes());
        }
        Some(FuelAttribution::CostCentre(name)) => {
            bytes.push(2);
            put_text(&mut bytes, name);
        }
        None => bytes.push(0),
    }
    let (tag, site) = match issue.site {
        FuelSite::Yard(id) => (1, id),
        FuelSite::Terminal(id) => (2, id),
        FuelSite::OnLine(id) => (3, id),
    };
    bytes.push(tag);
    bytes.extend_from_slice(&site.to_be_bytes());
    match &fragment.lot {
        FuelLotId::Opening(id) => {
            bytes.push(1);
            put_text(&mut bytes, id);
        }
        FuelLotId::Acquisition(id) => {
            bytes.push(2);
            put_text(&mut bytes, id);
        }
    }
    bytes.extend_from_slice(&fragment.acquired_by.to_bytes());
    bytes.extend_from_slice(&fragment.originating_pad.unwrap_or(0).to_be_bytes());
    bytes.extend_from_slice(&fragment.from_ml.to_be_bytes());
    bytes.extend_from_slice(&fragment.to_ml.to_be_bytes());
    bytes.push(u8::from(fragment.basis_known));
    match fragment.cents {
        Some(cents) => {
            bytes.push(1);
            bytes.extend_from_slice(&cents.to_be_bytes());
        }
        None => bytes.push(0),
    }
    bytes
}

type GroupKey = (FuelAttribution, Option<u32>, FuelPeriod);

fn group_issues(
    issues: &[FuelIssue],
    gaps: &mut BTreeSet<FuelGap>,
) -> Result<Vec<FuelGroup>, FuelError> {
    let mut groups: BTreeMap<GroupKey, (FuelValue, Vec<Vec<u8>>)> = BTreeMap::new();
    for issue in issues {
        let (Some(attribution), Some(period)) = (&issue.attribution, issue.period) else {
            continue;
        };
        for fragment in &issue.fragments {
            let key = (attribution.clone(), fragment.originating_pad, period);
            let (summary, lines) = groups.entry(key).or_default();
            add_value(
                summary,
                FuelValue {
                    millilitres: fragment.to_ml - fragment.from_ml,
                    known_cents: if fragment.basis_known {
                        fragment.cents
                    } else {
                        Some(0)
                    },
                    total_cents: fragment.cents,
                },
                &format!("group:{}", issue.id),
                gaps,
            )?;
            lines.push(fragment_line(issue, fragment));
        }
    }
    Ok(groups
        .into_iter()
        .map(
            |((attribution, originating_pad, period), (value, mut lines))| {
                lines.sort();
                let mut bytes = b"frr.ledger/fuel-priced-line-set/v1\0".to_vec();
                for bound in [period.after, period.through] {
                    match bound {
                        Some(tick) => {
                            bytes.push(1);
                            bytes.extend_from_slice(&tick.get().to_be_bytes());
                        }
                        None => bytes.push(0),
                    }
                }
                bytes.extend_from_slice(&(lines.len() as u64).to_be_bytes());
                for line in lines {
                    bytes.extend_from_slice(&(line.len() as u64).to_be_bytes());
                    bytes.extend_from_slice(&line);
                }
                FuelGroup {
                    attribution,
                    originating_pad,
                    period,
                    value,
                    lines_digest: ContentHash::hash(&bytes),
                }
            },
        )
        .collect())
}

fn validate_context(
    context: &FuelContext,
    until: Tick,
) -> Result<(BTreeSet<FuelLocation>, BTreeMap<FuelSite, String>), FuelError> {
    if until < context.opening_at {
        return Err(invalid("context", "horizon precedes opening"));
    }
    if context
        .period_ends
        .windows(2)
        .any(|pair| pair[0] >= pair[1])
    {
        return Err(invalid(
            "context",
            "book period ends must be strictly increasing",
        ));
    }
    let mut locations = BTreeSet::new();
    for location in &context.locations {
        if !valid_location(*location) {
            return Err(invalid(location_name(*location), "invalid stock location"));
        }
        locations.insert(*location);
    }
    let mut mappings = BTreeMap::new();
    for rule in &context.cost_centres {
        if !valid_site(rule.site) || !valid_label(&rule.cost_centre) {
            return Err(invalid("cost_centre", "invalid site or cost-centre label"));
        }
        if let Some(old) = mappings.insert(rule.site, rule.cost_centre.clone())
            && old != rule.cost_centre
        {
            return Err(FuelError::ConflictingIdentity(format!(
                "cost_centre:{:?}",
                rule.site
            )));
        }
    }
    Ok((locations, mappings))
}

fn validate_fact(
    fact: &FuelFact,
    context: &FuelContext,
    known: &BTreeSet<FuelLocation>,
) -> Result<(), FuelError> {
    let event = fact.committed_by();
    if event.t < context.opening_at {
        return Err(invalid("event", "committed event precedes opening"));
    }
    let locations = match fact {
        FuelFact::Acquired {
            id,
            pad,
            millilitres,
            ..
        } => {
            if !valid_id(id) || *millilitres == 0 {
                return Err(invalid(
                    format!("acquisition:{id}"),
                    "invalid receipt identity or zero quantity",
                ));
            }
            vec![FuelLocation::Pad(*pad)]
        }
        FuelFact::Refuelled {
            id,
            pad,
            locomotive,
            millilitres,
            ..
        } => {
            if !valid_id(id) || *millilitres == 0 {
                return Err(invalid(
                    format!("refuel:{id}"),
                    "invalid transfer identity or zero quantity",
                ));
            }
            vec![
                FuelLocation::Pad(*pad),
                FuelLocation::Locomotive(*locomotive),
            ]
        }
        FuelFact::Consumed {
            locomotive,
            train,
            site,
            from,
            to,
            ..
        } => {
            if *from < context.opening_at || from >= to || *to != event.t {
                return Err(invalid("consumption", "invalid or uncommitted interval"));
            }
            if !valid_site(*site)
                || train.is_some_and(|key| key.kind().code() != 2 || key.serial() == 0)
            {
                return Err(invalid("consumption", "invalid consumption site or train"));
            }
            vec![FuelLocation::Locomotive(*locomotive)]
        }
    };
    for location in locations {
        if !valid_location(location) {
            return Err(invalid(location_name(location), "invalid stock location"));
        }
        if !known.contains(&location) {
            return Err(FuelError::UnknownLocation(location));
        }
    }
    Ok(())
}

/// Rebuild one firm's visible fuel stock and expense from authenticated facts.
/// All prices are whole-lot USD cents on an explicitly synthetic basis. The
/// result is pure: cash moves only when the caller applies actual settlements.
pub fn fuel_fold(
    opening: &[OpeningLot],
    prices: &[SupplyPrice],
    facts: &[FuelFact],
    context: &FuelContext,
    until: Tick,
) -> Result<FuelFold, FuelError> {
    let (known, mappings) = validate_context(context, until)?;
    let mut book = Book {
        lots: Vec::new(),
        locations: known
            .iter()
            .map(|location| (*location, Vec::new()))
            .collect(),
    };
    let mut gaps = BTreeSet::new();
    let mut totals = FuelTotals::default();
    let mut opening_by_id = BTreeMap::new();
    for row in opening {
        if !valid_id(&row.id) || row.millilitres == 0 || row.acquired_by.t > context.opening_at {
            return Err(invalid(
                format!("opening:{}", row.id),
                "invalid opening lot",
            ));
        }
        if !valid_location(row.location) {
            return Err(invalid(
                format!("opening:{}", row.id),
                "invalid stock location",
            ));
        }
        if !known.contains(&row.location) {
            return Err(FuelError::UnknownLocation(row.location));
        }
        if let Some(old) = opening_by_id.insert(row.id.clone(), row)
            && old != row
        {
            return Err(FuelError::ConflictingIdentity(format!(
                "opening:{}",
                row.id
            )));
        }
    }
    let mut opening_rows: Vec<_> = opening_by_id.into_values().collect();
    opening_rows.sort_by_key(|row| (row.acquired_by, &row.id));
    for row in opening_rows {
        let source = format!("opening:{}", row.id);
        if row.total_cents.is_none() {
            gap(&mut gaps, &source, FuelGapKind::MissingBasis);
        }
        let amount = value(row.millilitres, row.total_cents, &source, &mut gaps);
        add_value(&mut totals.opening, amount, "total:opening", &mut gaps)?;
        book.add_lot(
            row.location,
            Lot {
                id: FuelLotId::Opening(row.id.clone()),
                acquired_by: row.acquired_by,
                originating_pad: match row.location {
                    FuelLocation::Pad(id) => Some(id),
                    _ => None,
                },
                quantity: row.millilitres,
                basis: row.total_cents,
            },
            context.opening_at,
        )?;
    }

    let mut prices_by_id = BTreeMap::new();
    for row in prices {
        if !valid_id(&row.receipt) || !valid_label(&row.supplier) {
            return Err(invalid(
                format!("price:{}", row.receipt),
                "invalid price identity or supplier",
            ));
        }
        if let Some(old) = prices_by_id.insert(row.receipt.clone(), row)
            && old != row
        {
            return Err(FuelError::ConflictingIdentity(format!(
                "price:{}",
                row.receipt
            )));
        }
    }
    let mut by_id = BTreeMap::new();
    for fact in facts.iter().filter(|fact| fact.committed_by().t <= until) {
        validate_fact(fact, context, &known)?;
        let id = fact_id(fact);
        if let Some(old) = by_id.insert(id.clone(), fact)
            && old != fact
        {
            return Err(FuelError::ConflictingIdentity(format!("fact:{id:?}")));
        }
    }
    let mut ordered: Vec<_> = by_id.into_iter().collect();
    ordered.sort_by_key(|(id, fact)| (fact.committed_by(), id.clone()));
    let mut event_kinds = BTreeMap::new();
    for (_, fact) in &ordered {
        let consumed = matches!(fact, FuelFact::Consumed { .. });
        if let Some(previous_consumed) = event_kinds.insert(fact.committed_by(), consumed)
            && (!previous_consumed || !consumed)
        {
            return Err(FuelError::ConflictingEvent(fact.committed_by()));
        }
    }

    let mut acquisitions = Vec::new();
    let mut payables = Vec::new();
    let mut transfers = Vec::new();
    let mut issues = Vec::new();
    let mut last_consumed_to = BTreeMap::new();
    for (_, fact) in ordered {
        match fact {
            FuelFact::Acquired {
                id,
                pad,
                millilitres,
                committed_by,
            } => {
                let source = format!("acquisition:{id}");
                let price = prices_by_id.get(id);
                if price.is_none() {
                    gap(&mut gaps, &source, FuelGapKind::MissingPrice);
                }
                let basis = price.and_then(|row| row.total_cents);
                if basis.is_none() {
                    gap(&mut gaps, &source, FuelGapKind::MissingBasis);
                }
                let amount = value(*millilitres, basis, &source, &mut gaps);
                add_value(&mut totals.acquired, amount, "total:acquired", &mut gaps)?;
                let supplier = price.map(|row| row.supplier.clone());
                let leg = format!("fuel:supply:{id}");
                if let (Some(supplier), Some(cents)) = (&supplier, amount.total_cents)
                    && cents > 0
                {
                    payables.push(Recognition {
                        leg: leg.clone(),
                        party: supplier.clone(),
                        family: "fuel_purchase".into(),
                        at_ms: committed_by.t.get(),
                        cents: -cents,
                    });
                }
                book.add_lot(
                    FuelLocation::Pad(*pad),
                    Lot {
                        id: FuelLotId::Acquisition(id.clone()),
                        acquired_by: *committed_by,
                        originating_pad: Some(*pad),
                        quantity: *millilitres,
                        basis,
                    },
                    committed_by.t,
                )?;
                acquisitions.push(FuelAcquisition {
                    id: id.clone(),
                    pad: *pad,
                    supplier,
                    committed_by: *committed_by,
                    value: amount,
                    leg,
                });
            }
            FuelFact::Refuelled {
                id,
                pad,
                locomotive,
                millilitres,
                committed_by,
            } => {
                let source = format!("refuel:{id}");
                let mut pieces =
                    book.take(FuelLocation::Pad(*pad), *millilitres, *committed_by, None)?;
                let (fragments, value) = book.describe(&pieces, &source, &mut gaps)?;
                for piece in &mut pieces {
                    piece.available_at = committed_by.t;
                }
                book.locations
                    .get_mut(&FuelLocation::Locomotive(*locomotive))
                    .ok_or(FuelError::UnknownLocation(FuelLocation::Locomotive(
                        *locomotive,
                    )))?
                    .extend(pieces);
                transfers.push(FuelTransfer {
                    id: id.clone(),
                    pad: *pad,
                    locomotive: *locomotive,
                    committed_by: *committed_by,
                    fragments,
                    value,
                });
            }
            FuelFact::Consumed {
                locomotive,
                train,
                site,
                from,
                to,
                millilitres,
                committed_by,
            } => {
                if last_consumed_to
                    .get(locomotive)
                    .is_some_and(|last| from < last)
                {
                    return Err(FuelError::OverlappingConsumption {
                        locomotive: *locomotive,
                        event: *committed_by,
                    });
                }
                last_consumed_to.insert(*locomotive, *to);
                let id = issue_id(*locomotive, *committed_by);
                let source = format!("issue:{id}");
                let pieces = book.take(
                    FuelLocation::Locomotive(*locomotive),
                    *millilitres,
                    *committed_by,
                    Some(*from),
                )?;
                let (fragments, value) = book.describe(&pieces, &source, &mut gaps)?;
                let attribution = train
                    .map(FuelAttribution::Train)
                    .or_else(|| mappings.get(site).cloned().map(FuelAttribution::CostCentre));
                if attribution.is_none() {
                    gap(&mut gaps, &source, FuelGapKind::Attribution);
                }
                let period = period_for(*from, *to, &context.period_ends);
                if period.is_none() {
                    gap(&mut gaps, &source, FuelGapKind::MonthSplit);
                }
                add_value(&mut totals.consumed, value, "total:consumed", &mut gaps)?;
                issues.push(FuelIssue {
                    id,
                    locomotive: *locomotive,
                    train: *train,
                    site: *site,
                    from: *from,
                    to: *to,
                    committed_by: *committed_by,
                    attribution,
                    period,
                    fragments,
                    value,
                });
            }
        }
    }
    let mut closing_lots = Vec::new();
    let mut stocks = Vec::new();
    for (location, pieces) in &book.locations {
        let mut ordered = pieces.clone();
        ordered.sort_by_key(|p| (book.lots[p.lot].acquired_by, &book.lots[p.lot].id, p.from));
        let (fragments, value) = book.describe(&ordered, &location_name(*location), &mut gaps)?;
        for fragment in fragments {
            closing_lots.push(FuelHolding {
                location: *location,
                fragment,
            });
        }
        add_value(&mut totals.closing, value, "total:closing", &mut gaps)?;
        stocks.push(FuelStock {
            location: *location,
            value,
        });
    }
    let groups = group_issues(&issues, &mut gaps)?;
    if u128::from(totals.opening.millilitres) + u128::from(totals.acquired.millilitres)
        != u128::from(totals.consumed.millilitres) + u128::from(totals.closing.millilitres)
    {
        return Err(invalid("conservation", "stock quantity does not reconcile"));
    }
    if let (Some(opening), Some(acquired), Some(consumed), Some(closing)) = (
        totals.opening.total_cents,
        totals.acquired.total_cents,
        totals.consumed.total_cents,
        totals.closing.total_cents,
    ) && i128::from(opening) + i128::from(acquired) != i128::from(consumed) + i128::from(closing)
    {
        return Err(invalid("conservation", "stock value does not reconcile"));
    }
    Ok(FuelFold {
        as_of: until,
        acquisitions,
        payables,
        transfers,
        issues,
        groups,
        closing_lots,
        stocks,
        totals,
        complete: gaps.is_empty(),
        gaps: gaps.into_iter().collect(),
    })
}

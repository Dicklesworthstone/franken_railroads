//! Section Gang. A proposal is an actor action. Only a committed simulation
//! event can grant track time, report a search, record work or lift a cap.
//! The desk does not issue real movement authority or price work.
#![forbid(unsafe_code)]

pub mod desk;
pub mod inspection;
mod slow;
mod window;
mod wire;
mod work;

pub use frr_assets::{MappingVersionId, MowCategory, RecordTime, SpanRef, TwinVersionRef};
pub use frr_core::{
    ContentHash,
    ids::ClaimRef,
    key::{
        AssetId, CapitalProjectRef, CompletedWorkId, EntityKey, EventKey, InstallationId,
        MaintainerRef, MaintenanceProgramRef, MowScheduleRef, ObligationRef, RenewalNeedId,
        WorkAttemptId, WorkScopeRef,
    },
    quantity::ReportUnit,
    service::EvidenceRef,
    time::{Tick, TickInterval},
};
pub use frr_degrade::{FindingRef, InterventionEffectRef};
pub use inspection::{InspectionId, InspectionMethod};
pub use slow::*;
pub use window::*;
pub use work::*;

use frr_core::{
    key::{EntityKindRegistry, KeyError},
    refusal::{self, RcRow},
};

macro_rules! reference {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub ContentHash);
    )+};
}
reference!(SimPossessionRef, ScheduleConflictRef, ServiceScenarioRef);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowId(pub EntityKey);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlowOrderId(pub EntityKey);

fn maintenance_key(code: u8, serial: u64) -> Result<EntityKey, KeyError> {
    let kinds = EntityKindRegistry::built_in()?;
    EntityKey::new_checked(kinds.kind(code)?, serial)
}

macro_rules! entity_id {
    ($name:ident,$code:literal,$label:literal) => {
        impl $name {
            /// The kernel assigns the serial. A proposal and its grant retain the same key.
            pub fn new(serial: u64) -> Result<Self, KeyError> {
                maintenance_key($code, serial).map(Self)
            }
            fn valid(self) -> bool {
                self.0.kind().code() == $code
                    && EntityKindRegistry::built_in()
                        .ok()
                        .and_then(|k| k.record($code))
                        .is_some_and(|r| r.name == $label)
            }
            pub fn to_bytes(self) -> [u8; 9] {
                let mut v = [1u8; 9];
                v[1..].copy_from_slice(&self.0.to_bytes());
                v
            }
            pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
                if bytes.len() != 9 || bytes[0] != 1 {
                    return None;
                }
                let key = EntityKey::from_bytes(&bytes[1..], EntityKindRegistry::built_in().ok()?)
                    .ok()?;
                let value = Self(key);
                value.valid().then_some(value)
            }
        }
    };
}
entity_id!(WindowId, 11, "WorkWindow");
entity_id!(SlowOrderId, 12, "SlowOrder");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MowRefusal {
    NoPossession { window: WindowId },
    UnknownWindow,
    NonForward,
    DuplicateIdentity,
    InvalidScope,
    InvalidSchedule,
    InvalidTransition,
    NoClearance,
    MissingPrerequisite,
    OverlappingPossession,
    WrongDisposition,
    InvalidQuantity,
    MissingAttempt,
    MissingCompletion,
    StaleRevision,
    WrongClearance,
    InvalidEvidence,
    WrongMapping,
    MissingDueEvent,
    Terminal,
    Arithmetic,
}

impl MowRefusal {
    /// The compiled registry is generated from registries/refusals.toml.
    /// No other validation error may borrow the missing-possession code.
    pub fn cab_row(self) -> Option<&'static RcRow> {
        if !matches!(self, Self::NoPossession { .. }) {
            return None;
        }
        let mut matches = refusal::all_rows().iter().filter(|row| {
            row.contexts.contains(&"BD-0103") && row.meaning.starts_with("Work without possession:")
        });
        let row = matches.next()?;
        matches.next().is_none().then_some(row)
    }
}

pub(crate) type Result<T, E = MowRefusal> = std::result::Result<T, E>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Qty {
    pub amount: i64,
    pub unit: ReportUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialRowId(pub u64);

/// Preserve track, geometry epoch and coordinate system. Split a wrapping
/// interval only at its own seam. Two touching half-open ranges do not overlap.
pub(crate) fn pieces(span: SpanRef) -> impl Iterator<Item = (u64, u64)> {
    let start = span.start().offset().get();
    let end = span.end().offset().get();
    let stop = if start > end {
        span.start().period().expect("wrapping span").get()
    } else {
        end
    };
    std::iter::once((start, stop)).chain((start > end && end != 0).then_some((0, end)))
}

pub(crate) fn same_axis(a: SpanRef, b: SpanRef) -> bool {
    a.link() == b.link() && a.track() == b.track() && a.start().period() == b.start().period()
}

pub(crate) fn overlaps(a: SpanRef, b: SpanRef) -> bool {
    same_axis(a, b) && pieces(a).any(|(s, e)| pieces(b).any(|(x, y)| s < y && x < e))
}

fn incompatible(a: SpanRef, b: SpanRef) -> bool {
    a.link().link == b.link().link
        && (a.link() != b.link() || a.start().period() != b.start().period())
}

/// Protection cannot infer separate tracks from an unresolved corridor.
/// This is deliberately asymmetric with work and inspection credit, which
/// require the exact slot and coordinate frame.
fn protected_overlap(a: SpanRef, b: SpanRef) -> Result<bool> {
    use frr_net_schema::TrackSlot::Corridor;
    if incompatible(a, b) {
        return Err(MowRefusal::WrongMapping);
    }
    Ok(a.link() == b.link()
        && (a.track() == b.track() || a.track() == Corridor || b.track() == Corridor)
        && pieces(a).any(|(s, e)| pieces(b).any(|(x, y)| s < y && x < e)))
}

fn mapped(span: SpanRef) -> frr_assets::MappedSpan {
    frr_assets::MappedSpan {
        span,
        role: frr_assets::SpanRole::InstalledOn,
    }
}

pub(crate) fn same_coverage(left: &[SpanRef], right: &[SpanRef]) -> bool {
    let want = right.iter().copied().map(mapped).collect::<Vec<_>>();
    frr_assets::exact_coverage(left.iter().copied().map(mapped), &want).is_ok()
}

pub(crate) fn validate_spans(spans: &[SpanRef]) -> Result<()> {
    if !same_coverage(spans, spans) {
        return Err(MowRefusal::InvalidScope);
    }
    for (i, &a) in spans.iter().enumerate() {
        if spans[..i].iter().any(|&b| incompatible(a, b)) {
            return Err(MowRefusal::InvalidScope);
        }
    }
    Ok(())
}

/// Count intersections only after checking for overlap. Equal total
/// lengths alone would let an uncovered gap hide behind repeated work.
pub(crate) fn subset(inside: &[SpanRef], outside: &[SpanRef]) -> bool {
    validate_spans(inside).is_ok()
        && inside.iter().all(|&s| {
            let mut covered = 0u128;
            for &o in outside.iter().filter(|&&o| same_axis(s, o)) {
                for (a, b) in pieces(s) {
                    for (x, y) in pieces(o) {
                        covered += u128::from(b.min(y).saturating_sub(a.max(x)));
                    }
                }
            }
            covered == u128::from(s.length().get())
        })
}

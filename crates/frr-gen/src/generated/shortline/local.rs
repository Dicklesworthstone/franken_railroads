//! Shortline industry leads, their physical approaches and the local job.
//! The six-car C4 switching exercise is an independent order on a fresh
//! opening. Customer deliveries use the cars' own destinations instead.
mod exchange;
mod replay;
mod witness;
mod yard;

use super::{GeneratedTables, Keys, ShortlineSetup, WorldError, invalid};
use crate::{LinkKind, SpurApproach};
use frr_core::{
    key::{EntityKey, PartyId, RfqId, ShipperSiteId, TrackEnd, TrackId},
    time::Tick,
};
use frr_yard::maneuver::ManeuverRefusal;
use serde::{Deserialize, Serialize};

pub use exchange::{ExchangeOrder, ExchangeReceipt, ExchangeTerms};
pub use replay::{CompletedWork, DeliveryRun};
pub use witness::{Request, SwitchingCut};
pub use yard::Classified;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Switching {
    move_ms: u32,
    coupling_ms: u32,
    runaround_ms: u32,
    placement_ms: u32,
    secure_ms: u32,
    setback_mm: u64,
    pub tare_kg: u64,
    helper_mm: u64,
    switcher_mm: u64,
    long_runaround_mm: u64,
    short_runaround_mm: u64,
}

impl Switching {
    pub(super) fn validate(self) -> Result<(), WorldError> {
        if [
            self.move_ms,
            self.coupling_ms,
            self.runaround_ms,
            self.placement_ms,
            self.secure_ms,
        ]
        .contains(&0)
            || [
                self.setback_mm,
                self.tare_kg,
                self.helper_mm,
                self.switcher_mm,
                self.short_runaround_mm,
            ]
            .contains(&0)
            || self.short_runaround_mm >= self.long_runaround_mm
        {
            return Err(invalid(
                "invalid Shortline switching rates or control lengths",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Runaround {
    pub track: TrackId,
    pub usable_mm: u64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Spur {
    pub ordinal: u32,
    pub site: EntityKey,
    pub shipper: PartyId,
    pub customer: ShipperSiteId,
    pub rfq: RfqId,
    pub track: TrackId,
    pub entry: TrackEnd,
    pub facing: bool,
    pub clear_mm: u64,
    pub escape: bool,
    pub runaround: Option<Runaround>,
    pub car: EntityKey,
    pub arrival: Tick,
}

#[derive(Debug, Serialize)]
pub struct LocalSetup {
    pub spurs: Vec<Spur>,
    pub switching: Switching,
    /// The C4 qualification replaces the scheduled tour at report time.
    pub trial_depart: Tick,
    pub road_engine: EntityKey,
    pub engine_mm: u64,
    sort: EntityKey,
    cut: EntityKey,
    pickup: EntityKey,
    outbound: EntityKey,
    helper: EntityKey,
    switcher: EntityKey,
    control_track: TrackId,
}

impl LocalSetup {
    pub fn sort_cut(&self) -> frr_yard::CutId {
        frr_yard::CutId(self.sort)
    }
}

/// A siding flanks a junction only if its two endpoints connect the
/// immediately preceding and following mainline links. No distance heuristic.
pub(super) fn build(
    t: &GeneratedTables,
    keys: &mut Keys,
    switching: Switching,
) -> Result<LocalSetup, WorldError> {
    let net = &t.network;
    let mut spurs = Vec::new();
    for (i, anchor) in net.customers.iter().enumerate() {
        let n = u32::try_from(i + 1).map_err(|_| invalid("customer ordinal overflow"))?;
        let mut spur = net
            .links
            .iter()
            .filter(|l| l.kind == LinkKind::CustomerSpur && l.to == *anchor);
        let link = spur
            .next()
            .ok_or_else(|| invalid("missing customer spur"))?;
        let facing = link
            .spur_approach
            .ok_or_else(|| invalid("missing spur approach"))?
            == SpurApproach::Facing;
        let escape = net.links.iter().any(|l| l.from == *anchor);
        if spur.next().is_some() || escape {
            return Err(invalid("unsupported multi-ended Shortline customer"));
        }
        let siding = net.links.iter().find(|s| {
            s.kind == LinkKind::PassingSiding
                && net
                    .links
                    .iter()
                    .any(|l| l.kind == LinkKind::Main && l.from == s.from && l.to == link.from)
                && net
                    .links
                    .iter()
                    .any(|l| l.kind == LinkKind::Main && l.from == link.from && l.to == s.to)
        });
        let runaround = if let Some(via) = siding {
            Some(Runaround {
                track: TrackId::new_checked(200 + n),
                usable_mm: via
                    .length
                    .get()
                    .checked_sub(switching.setback_mm)
                    .filter(|&d| d != 0)
                    .ok_or_else(|| invalid("siding without clearance"))?,
            })
        } else {
            None
        };
        if n == 4 && (!facing || runaround.is_some()) {
            return Err(invalid("C4 requires a facing spur without a bypass"));
        }
        let site = t
            .sites
            .iter()
            .find(|s| s.value.role == "customer" && s.value.anchor == anchor.to_bytes())
            .ok_or_else(|| invalid("spur without customer"))?
            .key;
        let car = t
            .orders
            .iter()
            .find(|o| o.value.destination == site)
            .ok_or_else(|| invalid("missing local order"))?
            .value
            .car;
        let arrival = t
            .services
            .iter()
            .find(|s| s.value.destination == site)
            .ok_or_else(|| invalid("missing local service"))?
            .value
            .window
            .end;
        spurs.push(Spur {
            ordinal: n,
            site,
            shipper: PartyId::new_checked(100 + u64::from(n)),
            customer: ShipperSiteId::new_checked(u64::from(n)),
            rfq: RfqId::new_checked(u64::from(n)),
            track: TrackId::new_checked(100 + n),
            entry: TrackEnd::A,
            facing,
            clear_mm: link.length.get(),
            escape,
            runaround,
            car,
            arrival,
        });
    }
    let power = t
        .vehicles
        .first()
        .filter(|r| r.value.locomotive)
        .ok_or_else(|| invalid("no local engine"))?;
    Ok(LocalSetup {
        spurs,
        switching,
        trial_depart: t
            .schedules
            .first()
            .ok_or_else(|| invalid("missing local report"))?
            .value
            .ready,
        road_engine: power.key,
        engine_mm: power.value.length_mm,
        sort: keys.mint(5, "flat inbound cut", 0)?,
        cut: keys.mint(5, "local set-out cut", 0)?,
        pickup: keys.mint(5, "customer released cut", 0)?,
        outbound: keys.mint(5, "partner interchange cut", 0)?,
        helper: keys.mint(7, "second locomotive control", 0)?,
        switcher: keys.mint(7, "industry switcher control", 0)?,
        control_track: TrackId::new_checked(300),
    })
}

/// Alternatives to a single order. Only AsDrawn and Reverse preserve the
/// original plant and power. The others are explicit scenario controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approach {
    AsDrawn,
    Reverse,
    Trailing,
    LongRunaround,
    SecondEngine,
    CustomerSwitcher,
    ShortRunaround,
    SplitAndDouble,
    RunaroundOut,
    Trap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalError {
    Invalid(&'static str),
    Maneuver(ManeuverRefusal),
    Yard(frr_yard::YardFault),
}

impl From<ManeuverRefusal> for LocalError {
    fn from(error: ManeuverRefusal) -> Self {
        Self::Maneuver(error)
    }
}
impl From<frr_yard::YardFault> for LocalError {
    fn from(error: frr_yard::YardFault) -> Self {
        Self::Yard(error)
    }
}
use LocalError::Invalid;

//! Canadian interswitching measurements supplied by the §26 resolver.
//!
//! The service point used for eligibility, the siding extent used for the
//! rate zone, and evidence that the interchange can hold cars are distinct.
//! This module consumes scoped decisions. It cannot mint a law or set a rate.
use super::{
    Cut,
    graph::Rule,
    view::{Leg, Permission, Predicate, Request},
};
use frr_claim::Membership;
use frr_core::{ContentHash, quantity::Mm};
use frr_net_schema::{
    ClaimId, FacilityId, InterchangeId, NetTime, PartyId, RightId, ValidSpan,
    rights::{DirectedSpan, TravelDirection},
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// A model assumption at M0, never a verified interpretation of the law.
    StraightLineHypothesis,
    AgencyFinding,
}

/// A closed radial uncertainty interval. Do not substitute the length of
/// the terminal carrier's track or the distance to the siding centroid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Radius {
    pub low: Mm,
    pub high: Mm,
    pub method: Method,
    pub evidence: ClaimId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Siding {
    /// Terminal-carrier track distances to the ends of the siding.
    pub near: Mm,
    pub far: Mm,
    pub carrier: PartyId,
    pub path: Vec<DirectedSpan>,
    pub evidence: ClaimId,
    /// Minimum radial distance over the siding, with positional uncertainty.
    pub radius: Radius,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub shipper: PartyId,
    pub point: FacilityId,
    pub interchange: InterchangeId,
    pub valid: ValidSpan,
    pub evidence: ClaimId,
    pub rule: Rule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holding {
    Storage(ClaimId),
    AgencyFinding(ClaimId),
}
impl Holding {
    pub fn evidence(self) -> ClaimId {
        match self {
            Self::Storage(c) | Self::AgencyFinding(c) => c,
        }
    }
}

/// The ledger binds one determination to a right at a particular
/// interchange. The physical connection and transfer are checked separately.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assessment {
    pub right: RightId,
    pub interchange: InterchangeId,
    pub point: FacilityId,
    pub holding: Holding,
    pub radius: Radius,
    pub siding: Siding,
    pub order: Option<Order>,
    pub time: NetTime,
    pub evidence: ClaimId,
    pub interchange_rule: Rule,
    pub radial_rule: Rule,
    pub zone_rule: Rule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    One,
    Two,
    Three,
    FourA,
    FourB,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    pub assessment: ContentHash,
    pub right: RightId,
    pub holding: Holding,
    pub point: FacilityId,
    pub radius: Radius,
    pub siding: Siding,
    pub zone: Zone,
    pub order: Option<Order>,
    pub interchange_rule: Rule,
    pub radial_rule: Rule,
    pub zone_rule: Rule,
}

type Failed = (Predicate, Permission);
const LIMIT: u64 = 30_000_000;

impl Radius {
    fn within(self) -> Result<(), Permission> {
        if self.low > self.high {
            Err(Permission::Conflicted)
        } else if self.high.get() <= LIMIT {
            Ok(())
        } else if self.low.get() > LIMIT {
            Err(Permission::OutsideScope)
        } else {
            Err(Permission::Unresolved)
        }
    }
    fn encode(self, data: &mut Vec<u8>) {
        data.extend(self.low.get().to_be_bytes());
        data.extend(self.high.get().to_be_bytes());
        data.push(u8::from(self.method == Method::AgencyFinding));
        data.extend(self.evidence.to_bytes());
    }
}

impl Siding {
    fn zone(&self) -> Result<Zone, Failed> {
        use Predicate::CanadianZone;
        if self.near > self.far || self.radius.low > self.radius.high {
            return Err((CanadianZone, Permission::Conflicted));
        }
        // A siding wholly or partly within a zone has its near end
        // inside the limit. A mean distance would skip short overlaps.
        let distance = if self.near != self.far && cfg!(feature = "mut-rights-centroid-only") {
            eprintln!("MUTANT_ACTIVATED: mut-rights-centroid-only (siding midpoint)");
            self.near.get().midpoint(self.far.get())
        } else if self.near != self.far && cfg!(feature = "mut-rights-far-end-only") {
            eprintln!("MUTANT_ACTIVATED: mut-rights-far-end-only (siding far end)");
            self.far.get()
        } else {
            self.near.get()
        };
        Ok(match distance {
            ..=6_400_000 => Zone::One,
            6_400_001..=10_000_000 => Zone::Two,
            10_000_001..=20_000_000 => Zone::Three,
            _ => {
                self.radius
                    .within()
                    .map_err(|state| (CanadianZone, state))?;
                if distance <= 40_000_000 {
                    Zone::FourA
                } else {
                    Zone::FourB
                }
            }
        })
    }
}

fn eligible(m: Membership) -> Result<(), Permission> {
    match m {
        Membership::Holds => Ok(()),
        Membership::Unresolved => Err(Permission::Unresolved),
        Membership::Conflicted => Err(Permission::Conflicted),
        Membership::Inactive => Err(Permission::OutsideScope),
    }
}

impl Assessment {
    /// The source claim id is not an input to its own payload.
    pub fn digest(&self) -> ContentHash {
        let mut bytes = b"frr.net.interswitching.v1\0".to_vec();
        bytes.extend(self.right.to_bytes());
        bytes.extend(self.interchange.to_bytes());
        bytes.extend(self.point.to_bytes());
        bytes.push(u8::from(matches!(self.holding, Holding::AgencyFinding(_))));
        bytes.extend(self.holding.evidence().to_bytes());
        self.radius.encode(&mut bytes);
        let s = &self.siding;
        bytes.extend(s.near.get().to_be_bytes());
        bytes.extend(s.far.get().to_be_bytes());
        bytes.extend(s.carrier.to_bytes());
        bytes.extend(s.evidence.to_bytes());
        s.radius.encode(&mut bytes);
        bytes.extend((s.path.len() as u64).to_be_bytes());
        for d in &s.path {
            bytes.extend(d.span.canonical_bytes());
            bytes.push(u8::from(d.direction == TravelDirection::Increasing));
        }
        if let Some(order) = &self.order {
            bytes.push(1);
            bytes.extend(order.shipper.to_bytes());
            bytes.extend(order.point.to_bytes());
            bytes.extend(order.interchange.to_bytes());
            bytes.extend(order.valid.canonical_bytes());
            bytes.extend(order.evidence.to_bytes());
            order.rule.encode(&mut bytes);
        } else {
            bytes.push(0)
        }
        bytes.extend(self.time.canonical_bytes());
        for rule in [self.interchange_rule, self.radial_rule, self.zone_rule] {
            rule.encode(&mut bytes);
        }
        ContentHash::hash(&bytes)
    }

    pub(super) fn evidence(&self) -> BTreeSet<ClaimId> {
        let mut claims = BTreeSet::from([
            self.evidence,
            self.holding.evidence(),
            self.siding.evidence,
            self.radius.evidence,
            self.siding.radius.evidence,
        ]);
        for r in [self.interchange_rule, self.radial_rule, self.zone_rule] {
            if let Rule::Determination(id) = r {
                claims.insert(id);
            }
        }
        claims
    }

    fn deeming(&self, cut: Cut<'_>, request: &Request) -> Result<Option<Order>, Failed> {
        use Permission::{Conflicted, OutsideScope, Unresolved};
        use Predicate::{CanadianOrder, CanadianRadius};
        let failed = match self.radius.within() {
            Ok(()) => return Ok(None),
            Err(Conflicted) => return Err((CanadianRadius, Conflicted)),
            Err(reason) => reason,
        };
        let Some(order) = &self.order else {
            return Err((CanadianRadius, failed));
        };
        if order.point != self.point
            || order.interchange != self.interchange
            || request.shipper.is_some_and(|s| s != order.shipper)
        {
            return Err((CanadianOrder, failed));
        }
        if request.shipper.is_none() {
            return Err((CanadianOrder, Unresolved));
        }
        match eligible(cut.membership(&order.valid.window)) {
            Ok(()) => Ok(Some(order.clone())),
            Err(OutsideScope) => Err((CanadianOrder, failed)),
            Err(reason) => Err((CanadianOrder, reason)),
        }
    }

    pub(super) fn assess(
        &self,
        cut: Cut<'_>,
        request: &Request,
        leg: &Leg,
        holding: ClaimId,
        point: FacilityId,
    ) -> Result<Witness, Failed> {
        use Predicate::{CanadianHoldingPlace, CanadianZone, Validity};
        if self.holding.evidence() != holding {
            return Err((CanadianHoldingPlace, Permission::Conflicted));
        }
        if self.right != leg.right
            || self.point != point
            || ![request.endpoints.origin, request.endpoints.destination].contains(&point)
        {
            return Err((Predicate::ShipmentEndpoints, Permission::OutsideScope));
        }
        if self.siding.carrier != leg.operator || self.siding.path != leg.route {
            return Err((CanadianZone, Permission::OutsideScope));
        }
        let path_length = self
            .siding
            .path
            .iter()
            .try_fold(0u64, |offset, d| offset.checked_add(d.span.length().get()));
        if path_length.is_none_or(|len| len < self.siding.far.get()) {
            return Err((CanadianZone, Permission::Conflicted));
        }
        eligible(cut.at(&self.time)).map_err(|state| (Validity, state))?;
        let order = self.deeming(cut, request)?;
        let zone = self.siding.zone()?;
        Ok(Witness {
            assessment: self.digest(),
            right: self.right,
            holding: self.holding,
            point: self.point,
            radius: self.radius,
            siding: self.siding.clone(),
            zone,
            order,
            interchange_rule: self.interchange_rule,
            radial_rule: self.radial_rule,
            zone_rule: self.zone_rule,
        })
    }
}

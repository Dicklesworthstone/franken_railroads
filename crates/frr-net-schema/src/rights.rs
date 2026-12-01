//! Scoped operating-leg admission for explicitly declared synthetic scenarios.
//!
//! These records are a parser-free execution projection of §12.7, not the
//! public-data `Right`/`NetTime` ledger. A finite scenario interval and its
//! declaration are mandatory: topology, ownership, a contracting carrier, or
//! an unknown expiry never supplies permission. Civil-time uncertainty and
//! inter-carrier handoffs remain the responsibility of their future producers.

mod admission;
pub mod search;
mod wire;

use std::collections::BTreeSet;

use frr_core::{ContentHash, ids::ScenarioEpochId, key::RailroadId, time::TickInterval};

use crate::SpanRef;

macro_rules! internal_id {
    ($name:ident) => {
        /// Internally minted identity, with no external identity contract.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u128);
        impl $name {
            pub const fn new(value: u128) -> Self {
                Self(value)
            }
            pub const fn get(self) -> u128 {
                self.0
            }
            pub const fn to_bytes(self) -> [u8; 16] {
                self.0.to_be_bytes()
            }
        }
    };
}

internal_id!(RightId);
internal_id!(FacilityId);
internal_id!(OperatingLegId);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TravelDirection {
    Increasing,
    Decreasing,
}

/// Direction follows the pinned span's measure, not a train's compass heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectedSpan {
    pub span: SpanRef,
    pub direction: TravelDirection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TrScope {
    Overhead,
    Local,
    Unspecified,
}

/// A bounded scenario projection; this is not the ledger's full `RightKind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatingRightKind {
    DirectOperation,
    Trackage { scope: TrScope },
    Haulage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OperatingAction {
    Transit,
    Pickup,
    Setout,
    Interchange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EndpointBasis {
    OperatingLeg,
    Shipment,
}

/// Named endpoints are independent of physical adjacency. Two industries on
/// the same span may have different service permissions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndpointPair {
    pub origin: FacilityId,
    pub destination: FacilityId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndpointConstraint {
    pub basis: EndpointBasis,
    pub endpoints: EndpointPair,
}

/// A synthetic declaration, explicitly pinned to a scenario clock. There is no
/// conversion from this record into a public claim or legal instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScenarioRightsEvidence {
    pub declaration: ContentHash,
    pub epoch: ScenarioEpochId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionSpec {
    pub id: RightId,
    pub kind: OperatingRightKind,
    pub operating_carrier: RailroadId,
    pub commercial_carrier: Option<RailroadId>,
    /// Ordered, versioned route. Repeated spans retain their positions.
    pub route: Vec<DirectedSpan>,
    pub actions: BTreeSet<OperatingAction>,
    /// Exact scenario traffic names, with no implicit class expansion.
    pub traffic: BTreeSet<String>,
    pub valid: TickInterval,
    pub endpoint_constraints: Vec<EndpointConstraint>,
    pub evidence: ScenarioRightsEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatingPermission {
    spec: PermissionSpec,
}

impl OperatingPermission {
    pub fn new(mut spec: PermissionSpec) -> Result<Self, RightsError> {
        validate_route(&spec.route)?;
        validate_window(spec.valid)?;
        if spec.actions.is_empty() || spec.traffic.is_empty() {
            return Err(RightsError::EmptyPermission);
        }
        for traffic in &spec.traffic {
            validate_traffic(traffic)?;
        }
        if spec.kind == OperatingRightKind::Haulage
            && !spec
                .commercial_carrier
                .is_some_and(|c| c != spec.operating_carrier)
        {
            return Err(RightsError::InvalidCarrierBinding);
        }
        spec.endpoint_constraints.sort_by_key(|c| c.basis);
        if spec
            .endpoint_constraints
            .windows(2)
            .any(|c| c[0].basis == c[1].basis)
        {
            return Err(RightsError::DuplicateEndpointBasis);
        }
        Ok(Self { spec })
    }
    pub fn spec(&self) -> &PermissionSpec {
        &self.spec
    }
    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegSpec {
    pub id: OperatingLegId,
    pub operating_carrier: RailroadId,
    pub commercial_carrier: Option<RailroadId>,
    pub route: Vec<DirectedSpan>,
    pub action: OperatingAction,
    pub traffic: String,
    /// Entire modeled leg, including rear clearance. Admission requires its
    /// whole half-open interval to be supported by the pinned permission.
    pub window: TickInterval,
    pub leg_endpoints: Option<EndpointPair>,
    pub shipment_endpoints: Option<EndpointPair>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperatingLeg {
    spec: LegSpec,
    permission: OperatingPermission,
}

impl OperatingLeg {
    /// Structural validation preserves semantically inadmissible candidates,
    /// so a search can retain the exact scoped finding instead of dropping it.
    pub fn new(spec: LegSpec, permission: OperatingPermission) -> Result<Self, RightsError> {
        validate_route(&spec.route)?;
        validate_window(spec.window)?;
        validate_traffic(&spec.traffic)?;
        Ok(Self { spec, permission })
    }
    pub fn spec(&self) -> &LegSpec {
        &self.spec
    }
    pub fn permission(&self) -> &OperatingPermission {
        &self.permission
    }
    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

/// Supply actual requested endpoints and operating identity independently of
/// the witness. At reservation use intended occupancy; at entry recompute the
/// remaining occupancy interval from actual entry and planned rear clearance.
/// The caller persists `position` and validates physical route continuity.
#[derive(Clone, Copy, Debug)]
pub struct AdmissionRequest<'a> {
    pub position: usize,
    pub route: &'a [DirectedSpan],
    pub operating_carrier: RailroadId,
    pub commercial_carrier: Option<RailroadId>,
    pub action: OperatingAction,
    pub traffic: &'a str,
    pub window: TickInterval,
    pub epoch: ScenarioEpochId,
    pub leg_endpoints: Option<EndpointPair>,
    pub shipment_endpoints: Option<EndpointPair>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionState {
    OutsideScope,
    Unresolved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightsPredicate {
    Epoch,
    Continuation,
    Span,
    Direction,
    OperatingCarrier,
    CommercialCarrier,
    Action,
    Traffic,
    Validity,
    LegEndpoints,
    ShipmentEndpoints,
    EndpointMapping(EndpointBasis),
    EndpointRelation(EndpointBasis),
    LocalScope,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RightsFinding {
    pub leg: OperatingLegId,
    pub right: RightId,
    pub predicate: RightsPredicate,
    pub state: PermissionState,
    /// Present only for an operator mismatch after all other checks passed.
    pub capable_carrier: Option<RailroadId>,
    pub evidence: ScenarioRightsEvidence,
}

impl std::fmt::Display for RightsFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "operating leg {} right {}: {:?} {:?}; capable carrier {:?}",
            self.leg.get(),
            self.right.get(),
            self.state,
            self.predicate,
            self.capable_carrier
        )
    }
}
impl std::error::Error for RightsFinding {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdmittedOperation {
    pub leg: OperatingLegId,
    pub right: RightId,
    pub operating_carrier: RailroadId,
    pub commercial_carrier: Option<RailroadId>,
    pub action: OperatingAction,
    pub window: TickInterval,
    pub evidence: ScenarioRightsEvidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightsError {
    InvalidRoute,
    InvalidInterval,
    EmptyPermission,
    InvalidTraffic,
    InvalidCarrierBinding,
    DuplicateEndpointBasis,
    InvalidEncoding,
}
impl std::fmt::Display for RightsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "operating-rights schema error: {self:?}")
    }
}
impl std::error::Error for RightsError {}

fn validate_route(route: &[DirectedSpan]) -> Result<(), RightsError> {
    if route.is_empty() {
        Err(RightsError::InvalidRoute)
    } else {
        Ok(())
    }
}
fn validate_window(window: TickInterval) -> Result<(), RightsError> {
    if window.start >= window.end {
        Err(RightsError::InvalidInterval)
    } else {
        Ok(())
    }
}
fn validate_traffic(traffic: &str) -> Result<(), RightsError> {
    if traffic.is_empty() || traffic.trim() != traffic || traffic.chars().any(char::is_control) {
        Err(RightsError::InvalidTraffic)
    } else {
        Ok(())
    }
}

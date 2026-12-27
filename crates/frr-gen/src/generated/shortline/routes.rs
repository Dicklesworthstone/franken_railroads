//! Physical evidence for one sealed Shortline. D3 owns profile identities,
//! D6 resolves the dated bridge, and the D5 caller admits the actual load.
mod profile;
mod rating;
pub use profile::Section;
pub use rating::Bridge;

use super::{Digest, EntityKey, GeneratedTables, ShortlineSetup, Tick, WorldError, invalid, root};
use crate::{generated::permissions, movement::corridor::Passage};
use frr_core::time::TickInterval;
use frr_net_schema::{
    ClearanceProfile, ClearanceStatus, EnvelopeBasis, EnvelopeSide, FacilityId, SpanRef,
    rights::{AdmissionRequest, DirectedSpan, EndpointPair, OperatingAction, TravelDirection},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dimensions {
    outline_mm: [i32; 3],
    pub length_mm: u32,
    pub truck_centres_mm: u32,
    pub axles_mm: Vec<u32>,
    pub normal_gross_kg: u32,
    pub max_axle_kg: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Terms {
    free_mm: [i32; 3],
    industry_mm: [i32; 3],
    bridge_mm: [i32; 3],
    pub tolerance_mm: u32,
    rail_centres_mm: u32,
    cant_mm: u32,
    allowance_mm: [i32; 2],
    pub locomotive: Dimensions,
    pub car: Dimensions,
}

fn rectangle([w, bottom, top]: [i32; 3]) -> Result<Vec<(i32, i32)>, WorldError> {
    if w <= 0 || bottom >= top {
        return Err(invalid("empty Shortline clearance polygon"));
    }
    Ok(vec![(-w, bottom), (w, bottom), (w, top), (-w, top)])
}

impl Terms {
    pub(super) fn validate(&self) -> Result<(), WorldError> {
        if self.rail_centres_mm == 0
            || self.cant_mm >= self.rail_centres_mm
            || self.tolerance_mm == 0
            || self.allowance_mm.iter().any(|&a| a < 0)
        {
            return Err(invalid("invalid Shortline curve or clearance allowance"));
        }
        for shape in [self.free_mm, self.industry_mm, self.bridge_mm] {
            rectangle(shape)?;
        }
        for unit in [&self.car, &self.locomotive] {
            rectangle(unit.outline_mm)?;
            if unit.normal_gross_kg == 0
                || unit.max_axle_kg == 0
                || unit.truck_centres_mm == 0
                || unit.truck_centres_mm >= unit.length_mm
                || unit.length_mm == u32::MAX
                || unit.axles_mm.len() < 2
                || unit.axles_mm.windows(2).any(|w| w[0] >= w[1])
                || unit.axles_mm.iter().any(|&a| a > unit.length_mm)
            {
                return Err(invalid("invalid Shortline vehicle dimensions or limits"));
            }
        }
        Ok(())
    }

    pub fn dimensions(&self, locomotive: bool) -> &Dimensions {
        if locomotive {
            &self.locomotive
        } else {
            &self.car
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct RouteBook {
    pub terms: Terms,
    pub sections: Vec<Section>,
    pub bridge: Bridge,
    pub network: Digest,
    pub card: Digest,
}

impl RouteBook {
    /// Kinematic allowances are part of the authored Shortline inputs. A
    /// different car, load revision or allowance changes the D3 reference.
    pub fn loaded(
        &self,
        entity: EntityKey,
        lading_revision: u32,
        locomotive: bool,
    ) -> Result<ClearanceProfile, WorldError> {
        let [w, b, t] = self.terms.dimensions(locomotive).outline_mm;
        let [x, z] = self.terms.allowance_mm;
        let error = || invalid("loaded outline overflow");
        let outline = rectangle([
            w.checked_add(x).ok_or_else(error)?,
            b.checked_sub(z).ok_or_else(error)?,
            t.checked_add(z).ok_or_else(error)?,
        ])?;
        Ok(ClearanceProfile {
            side: EnvelopeSide::VehicleLoaded {
                entity,
                lading_revision,
            },
            basis: EnvelopeBasis::Kinematic {
                allowances: root("frr.gen.shortline.allowances/v1", (self.card, x, z))?,
            },
            outline,
            support: None,
            curve: None,
            evidence: vec![],
            status: ClearanceStatus::ScenarioEnvelope { card: self.card },
        })
    }

    /// Partition the complete physical track, before reversing into encounter
    /// order. Gaps, duplicate coverage or wrong geometry are not a tangent.
    pub fn coverage(
        &self,
        span: SpanRef,
        direction: TravelDirection,
    ) -> Result<Vec<&Section>, WorldError> {
        let mut sections = Vec::new();
        let mut next = span.start();
        for row in self
            .sections
            .iter()
            .filter(|r| r.span.link() == span.link() && r.span.track() == span.track())
        {
            if row.span.start() != next
                || !row.clearance.supports_route(row.span, self.card)
                || row.clearance.basis != EnvelopeBasis::Static
            {
                return Err(invalid("incomplete Shortline track clearance"));
            }
            sections.push(row);
            next = row.span.end();
        }
        if next != span.end() || sections.is_empty() {
            return Err(invalid("missing Shortline track clearance"));
        }
        if direction == TravelDirection::Decreasing {
            sections.reverse();
        }
        Ok(sections)
    }
}

pub struct Visit<'a> {
    pub section: &'a Section,
    pub direction: TravelDirection,
    pub occupied: TickInterval,
}

impl RouteBook {
    fn visits(
        &self,
        route: &[DirectedSpan],
        path: &[Passage],
        length: u64,
    ) -> Result<Vec<Visit<'_>>, WorldError> {
        let mut visits = Vec::new();
        for (i, step) in route.iter().enumerate() {
            for section in self.coverage(step.span, step.direction)? {
                let offset = match step.direction {
                    TravelDirection::Increasing => section.span.start().offset().get(),
                    TravelDirection::Decreasing => {
                        step.span.end().offset().get() - section.span.end().offset().get()
                    }
                };
                let arrival =
                    |distance| super::recovery::advance(path[i].enter, distance, &route[i..]);
                let clear = offset
                    .checked_add(section.span.length().get())
                    .and_then(|v| v.checked_add(length))
                    .ok_or_else(|| invalid("clearance interval overflow"))?;
                let occupied = TickInterval {
                    start: arrival(offset)?,
                    end: arrival(clear)?,
                };
                if occupied.is_empty() || occupied.end > path[i].clear {
                    return Err(invalid("movement outside the authorized track window"));
                }
                visits.push(Visit {
                    section,
                    direction: step.direction,
                    occupied,
                });
            }
        }
        Ok(visits)
    }
}

pub struct ServicePath<'a> {
    pub intervals: Vec<Visit<'a>>,
    pub train: EntityKey,
    /// Leading engine followed by the loaded cut in encounter order.
    pub vehicles: Vec<EntityKey>,
    pub passages: Vec<Passage>,
}

impl ShortlineSetup {
    /// Each placement removes exactly one car. The final customer releases
    /// its car back to the local before the last leg to interchange.
    pub fn service_path(
        &self,
        t: &GeneratedTables,
        index: usize,
    ) -> Result<ServicePath<'_>, WorldError> {
        let service = t
            .services
            .get(index)
            .ok_or_else(|| invalid("missing local service"))?;
        let row = &service.value;
        let leg = t
            .legs
            .get(index)
            .ok_or_else(|| invalid("missing local leg"))?;
        let spec = leg.spec();
        let calls = self.local.spurs.len();
        if index > calls
            || calls == 0
            || t.services.len() != calls + 1
            || t.legs.len() != t.services.len()
            || row.operating_leg != leg.digest()
            || row.window != spec.window
            || row.train != self.lead.train
            || self.card != self.routes.card
            || self.routes.network != t.network.digest()
        {
            return Err(invalid("inconsistent route inputs"));
        }
        let mut vehicles = vec![self.local.road_engine];
        vehicles.extend(
            self.blocks
                .iter()
                .flat_map(|b| b.cars.iter().rev().copied())
                .skip(index.min(calls - 1)),
        );
        if vehicles.len() != 1 + (calls - index).max(1) {
            return Err(invalid("incomplete local cut"));
        }
        let length = vehicles
            .iter()
            .try_fold(0_u64, |len, id| {
                let car = t.vehicles.iter().find(|v| v.key == *id)?;
                len.checked_add(car.value.length_mm)
            })
            .ok_or_else(|| invalid("invalid consist length"))?;
        let passages = super::recovery::path(&t.network, leg, row.window.start, length)?;
        let first = passages
            .first()
            .ok_or_else(|| invalid("no departure span"))?;
        let last = passages.last().ok_or_else(|| invalid("no arrival span"))?;
        let at = |id, a| t.sites.iter().any(|s| s.key == id && s.value.anchor == a);
        let exchange = index == calls;
        let destination = if exchange {
            row.origin
        } else {
            row.destination
        };
        if last.clear != row.window.end
            || !at(row.origin, first.from.to_bytes())
            || !at(row.destination, last.to.to_bytes())
            || !self
                .local
                .spurs
                .iter()
                .any(|s| s.site == destination && s.car == vehicles[1])
            || (exchange && last.to != t.network.interchange)
            || (index > 0 && t.services[index - 1].value.destination != row.origin)
            || (index == 0
                && (first.from != t.network.yard || row.window.start != self.recovery.departure))
        {
            return Err(invalid("wrong Shortline stop, consist or clearance"));
        }
        leg.admit(AdmissionRequest {
            position: 0,
            route: &spec.route,
            operating_carrier: self.assignment.carrier,
            commercial_carrier: None,
            action: if exchange {
                OperatingAction::Interchange
            } else {
                OperatingAction::Setout
            },
            traffic: permissions::TRAFFIC,
            window: row.window,
            epoch: self.epoch.id(),
            leg_endpoints: Some(EndpointPair {
                origin: FacilityId::new(first.from.get()),
                destination: FacilityId::new(last.to.get()),
            }),
            shipment_endpoints: None,
        })
        .map_err(|_| invalid(permissions::UNAUTHORIZED))?;
        Ok(ServicePath {
            intervals: self.routes.visits(&spec.route, &passages, length)?,
            train: row.train,
            vehicles,
            passages,
        })
    }
}

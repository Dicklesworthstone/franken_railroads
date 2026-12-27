//! Traffic classification and time-expanded conservation.
use super::{
    CheckInput, RepairHint, Traffic,
    admission::Findings,
    capacity::{CapacityWindow, Occupancy, check_capacity},
    flow::{FlowFault, FlowUnit},
    registry::Unit,
};
use crate::schema::{
    Block, BlockDest, NodeRef, OperatingPlanBody, ResourceRef, ServiceSymbol, StopWork,
    TrafficSelector,
};
use frr_core::time::TickInterval;
use std::collections::{BTreeMap, BTreeSet};

fn matches(selector: &TrafficSelector, traffic: &Traffic) -> bool {
    selector.destinations.contains(&traffic.destination)
        && selector.car_types.contains(&traffic.car_type)
        && selector.commodity_groups.contains(&traffic.commodity)
}

fn carries(body: &OperatingPlanBody, symbol: ServiceSymbol, block: &Block) -> bool {
    let origin = NodeRef::Yard(block.origin);
    body.services
        .iter()
        .filter(|s| s.symbol == symbol)
        .any(|s| {
            s.blocks.iter().any(|b| {
                if b.block != block.id || b.picked_up != origin {
                    return false;
                }
                let destination = match (&block.to, b.set_out) {
                    (BlockDest::Yard(y), NodeRef::Yard(at)) => *y == at,
                    (BlockDest::Interchange(i), NodeRef::Interchange(at)) => *i == at,
                    (BlockDest::CustomerZone(sites), NodeRef::Customer(site)) => {
                        sites.contains(&site)
                    }
                    _ => false,
                };
                destination
                    && s.stops.iter().enumerate().any(|(i, stop)| {
                        stop.at == origin
                            && stop.work.contains(&StopWork::PickUp(block.id))
                            && stop.validate().is_ok()
                            && s.stops[i + 1..].iter().any(|later| {
                                later.at == b.set_out
                                    && later.work.contains(&StopWork::SetOut(block.id))
                            })
                    })
            })
        })
}

pub(super) fn blocking(body: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    let plan = &body.blocking;
    let mut blocks = BTreeMap::new();
    for b in &plan.blocks {
        if blocks.insert(b.id, b.origin).is_some()
            || !plan
                .carried_by
                .iter()
                .any(|&(id, s)| id == b.id && carries(body, s, b))
        {
            out.add(&[], 1, Unit::Count, None);
        }
    }
    for &(id, service) in &plan.carried_by {
        if !plan
            .blocks
            .iter()
            .any(|b| b.id == id && carries(body, service, b))
        {
            out.add(&[], 1, Unit::Count, None);
        }
    }
    for service in &body.services {
        let mut positions = BTreeSet::new();
        let mut handled = BTreeSet::new();
        for standing in &service.blocks {
            if !positions.insert(standing.position)
                || !handled.insert(standing.block)
                || !plan.carried_by.contains(&(standing.block, service.symbol))
            {
                out.add(&[], 1, Unit::Count, None);
            }
        }
        for stop in &service.stops {
            if stop.work.iter().any(|work| match work {
                StopWork::PickUp(id) | StopWork::SetOut(id) => !handled.contains(id),
                _ => false,
            }) {
                out.add(&[], 1, Unit::Count, None);
            }
        }
    }
    for rule in &plan.rules {
        if blocks.get(&rule.block) != Some(&rule.at) {
            out.add(&[], 1, Unit::Count, None);
        }
    }
    for traffic in &input.traffic {
        if traffic.path.is_empty() {
            out.reassign(traffic.car);
        }
        for &yard in &traffic.path {
            let destinations: BTreeSet<_> = plan
                .rules
                .iter()
                .filter(|r| r.at == yard && matches(&r.traffic, traffic))
                .map(|r| r.block)
                .collect();
            if destinations.len() != 1 {
                out.add(
                    &[traffic.car],
                    destinations.len().abs_diff(1) as i128,
                    Unit::Count,
                    Some(RepairHint::Reassign),
                );
            }
        }
    }
}

pub(super) fn conservation(_: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    let mut active = BTreeSet::new();
    for trip in &input.active_trips {
        if !active.insert(trip.car) {
            out.add(&[trip.car], 1, Unit::Count, Some(RepairHint::Drop));
        }
    }
    for submission in &input.flows {
        if let Err(fault) = submission.certify() {
            let unit = match submission.network.unit {
                FlowUnit::Cars => Unit::Count,
                FlowUnit::Millimetres => Unit::Mm,
            };
            match fault {
                FlowFault::Balance { node, actual } => {
                    let difference = actual - i128::from(submission.network.demands[node]);
                    out.add(&[], difference.abs(), unit, None);
                }
                FlowFault::Capacity { arc } => {
                    let flow = i128::from(submission.flows[arc]);
                    let cap = i128::from(submission.network.arcs[arc].capacity);
                    out.add(&[], if flow < 0 { -flow } else { flow - cap }, unit, None);
                }
                _ => out.add(&[], 1, Unit::Count, None),
            }
        }
    }
}

pub(super) fn capacity(_: &OperatingPlanBody, input: &CheckInput, out: &mut Findings<'_>) {
    let supply: Vec<_> = input
        .supply
        .iter()
        .map(|s| CapacityWindow {
            resource: s.resource,
            interval: s.window,
            capacity: s.quantity,
        })
        .collect();
    let claims: Vec<_> = input
        .claims
        .iter()
        .map(|c| Occupancy {
            resource: c.resource,
            interval: TickInterval {
                start: c.from,
                end: c.to,
            },
            quantity: c.qty,
            source: c.by,
        })
        .collect();
    match check_capacity(&supply, &claims) {
        Err(_) => out.add(&[], 1, Unit::Count, None),
        Ok(report) => {
            for conflict in report.conflicts {
                let mobile = match conflict.resource {
                    ResourceRef::Employee(key) | ResourceRef::Power(key) => Some(key),
                    _ => None,
                };
                out.add(
                    mobile.as_slice(),
                    i128::from(conflict.required) - i128::from(conflict.capacity),
                    Unit::Count,
                    Some(RepairHint::AddCapacity {
                        resource: conflict.resource,
                    }),
                );
            }
        }
    }
}

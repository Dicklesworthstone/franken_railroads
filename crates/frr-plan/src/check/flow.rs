//! Independent exact minimum-cost flow check for a declared freight model (§16.5).
//! The caller supplies the authoritative, ordered model. Any omitted arc, even
//! one carrying zero flow, changes its identity. Optimality covers that model.

use frr_core::{Digest, money::Currency};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowUnit {
    Cars,
    Millimetres,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowArc {
    pub from: usize,
    pub to: usize,
    pub capacity: i64,
    /// Minor currency units per unit of flow.
    pub unit_cost: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowModel {
    /// Identity of the domain inputs, including the node and arc interpretation.
    pub context: Digest,
    pub unit: FlowUnit,
    pub currency: Currency,
    /// Required net inflow. Sources have negative demand.
    pub demands: Vec<i64>,
    pub arcs: Vec<FlowArc>,
}

impl FlowModel {
    pub fn digest(&self) -> Digest {
        let mut bytes = b"frr-plan/flow-model/v1\0".to_vec();
        bytes.extend(self.context.to_bytes());
        bytes.push(match self.unit {
            FlowUnit::Cars => 0,
            FlowUnit::Millimetres => 1,
        });
        bytes.push(self.currency.code());
        bytes.extend((self.demands.len() as u64).to_be_bytes());
        for demand in &self.demands {
            bytes.extend(demand.to_be_bytes());
        }
        bytes.extend((self.arcs.len() as u64).to_be_bytes());
        for arc in &self.arcs {
            bytes.extend((arc.from as u64).to_be_bytes());
            bytes.extend((arc.to as u64).to_be_bytes());
            bytes.extend(arc.capacity.to_be_bytes());
            bytes.extend(arc.unit_cost.to_be_bytes());
        }
        Digest::hash(&bytes)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResidualStep {
    pub arc: usize,
    pub reverse: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowFault {
    ModelMismatch,
    FlowCount,
    Endpoint { arc: usize },
    Capacity { arc: usize },
    Balance { node: usize, actual: i128 },
    Objective { actual: i128 },
    ImprovingCycle(Vec<ResidualStep>),
    PotentialCount,
    ReducedCost(ResidualStep),
    Overflow,
}

/// An exact minimum for this particular integer model and returned allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowReceipt {
    pub model: Digest,
    pub witness: Digest,
    pub objective: i128,
}

struct ResidualArc {
    from: usize,
    to: usize,
    cost: i128,
    step: ResidualStep,
}

/// Check both primal feasibility and optimality. Optional node potentials give
/// a linear-time proof. Without potentials, search all residual components,
/// including circulations disconnected from supply or demand.
pub fn check_flow(
    model: &FlowModel,
    proposed_model: Digest,
    flows: &[i64],
    objective: i128,
    potentials: Option<&[i64]>,
) -> Result<FlowReceipt, FlowFault> {
    let digest = model.digest();
    if proposed_model != digest {
        return Err(FlowFault::ModelMismatch);
    }
    if flows.len() != model.arcs.len() {
        return Err(FlowFault::FlowCount);
    }
    let mut net = vec![0i128; model.demands.len()];
    let mut cost = Some(0i128);
    let mut residual = Vec::new();
    for (i, (&flow, arc)) in flows.iter().zip(&model.arcs).enumerate() {
        if arc.from >= net.len() || arc.to >= net.len() {
            return Err(FlowFault::Endpoint { arc: i });
        }
        if flow < 0 || flow > arc.capacity {
            return Err(FlowFault::Capacity { arc: i });
        }
        net[arc.from] -= i128::from(flow);
        net[arc.to] += i128::from(flow);
        let weight = i128::from(arc.unit_cost);
        cost = cost.and_then(|subtotal| subtotal.checked_add(i128::from(flow) * weight));
        if flow < arc.capacity {
            residual.push(ResidualArc {
                from: arc.from,
                to: arc.to,
                cost: weight,
                step: ResidualStep {
                    arc: i,
                    reverse: false,
                },
            });
        }
        if flow > 0 {
            residual.push(ResidualArc {
                from: arc.to,
                to: arc.from,
                cost: -weight,
                step: ResidualStep {
                    arc: i,
                    reverse: true,
                },
            });
        }
    }
    for (node, (&actual, &required)) in net.iter().zip(&model.demands).enumerate() {
        if actual != i128::from(required) {
            return Err(FlowFault::Balance { node, actual });
        }
    }
    let cost = match cost {
        Some(total) => total,
        None => sum_offsetting_costs(&model.arcs, flows)?,
    };
    if cost != objective {
        return Err(FlowFault::Objective { actual: cost });
    }
    match potentials {
        Some(p) => {
            if p.len() != net.len() {
                return Err(FlowFault::PotentialCount);
            }
            for edge in &residual {
                if edge.cost + i128::from(p[edge.from]) - i128::from(p[edge.to]) < 0 {
                    return Err(FlowFault::ReducedCost(edge.step));
                }
            }
        }
        None => check_cycles(net.len(), &residual)?,
    }
    let mut bytes = b"frr-plan/flow-witness/v1\0".to_vec();
    bytes.extend(digest.to_bytes());
    for flow in flows {
        bytes.extend(flow.to_be_bytes());
    }
    Ok(FlowReceipt {
        model: digest,
        witness: Digest::hash(&bytes),
        objective: cost,
    })
}

// An ordered subtotal can overflow even when the full objective fits. On
// that rare path, take a term of the opposite sign whenever possible. Such
// an addition always fits. Once only one sign remains, overflow is final.
fn sum_offsetting_costs(arcs: &[FlowArc], flows: &[i64]) -> Result<i128, FlowFault> {
    let terms = arcs
        .iter()
        .zip(flows)
        .map(|(arc, &flow)| i128::from(arc.unit_cost) * i128::from(flow));
    let mut charges = terms.clone().filter(|&term| term > 0);
    let mut credits = terms.filter(|&term| term < 0);
    let mut total = 0i128;
    loop {
        let next = if total < 0 {
            charges.next().or_else(|| credits.next())
        } else {
            credits.next().or_else(|| charges.next())
        };
        let Some(term) = next else { return Ok(total) };
        total = total.checked_add(term).ok_or(FlowFault::Overflow)?;
    }
}

fn check_cycles(nodes: usize, edges: &[ResidualArc]) -> Result<(), FlowFault> {
    // Zero initial distances are equivalent to a new source reaching every node.
    let mut distance = vec![0i128; nodes];
    let mut predecessor = vec![0; nodes];
    for pass in 0..nodes {
        let mut last = None;
        for (i, edge) in edges.iter().enumerate() {
            let candidate = distance[edge.from]
                .checked_add(edge.cost)
                .ok_or(FlowFault::Overflow)?;
            if candidate < distance[edge.to] {
                distance[edge.to] = candidate;
                predecessor[edge.to] = i;
                last = Some(edge.to);
            }
        }
        let Some(mut node) = last else { return Ok(()) };
        if pass + 1 == nodes {
            // Walk past the tail into the negative cycle, then return it in traversal order.
            for _ in 0..nodes {
                node = edges[predecessor[node]].from;
            }
            let start = node;
            let mut cycle = Vec::new();
            loop {
                let edge = &edges[predecessor[node]];
                cycle.push(edge.step);
                node = edge.from;
                if node == start {
                    break;
                }
            }
            cycle.reverse();
            return Err(FlowFault::ImprovingCycle(cycle));
        }
    }
    Ok(())
}

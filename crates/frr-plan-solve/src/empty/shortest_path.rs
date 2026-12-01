//! Successive shortest augmenting paths with reduced-cost Dijkstra. The
//! empty-car encoder gives every original arc a nonnegative integral cost.
//! Each augmentation moves its bottleneck quantity, not one car at a time.

use super::{FlowModel, SolveFault};
use std::{cmp::Reverse, collections::BinaryHeap};

struct Edge {
    to: usize,
    reverse: usize,
    available: i64,
    cost: i128,
}

fn add(graph: &mut [Vec<Edge>], from: usize, to: usize, capacity: i64, cost: i64) -> usize {
    // Every physical arc advances time or enters an order/reserve node.
    debug_assert_ne!(from, to);
    let forward = graph[from].len();
    let reverse = graph[to].len();
    graph[from].push(Edge {
        to,
        reverse,
        available: capacity,
        cost: i128::from(cost),
    });
    graph[to].push(Edge {
        to: from,
        reverse: forward,
        available: 0,
        cost: -i128::from(cost),
    });
    forward
}

pub(super) struct Allocation {
    pub flows: Vec<i64>,
    pub objective: i128,
    pub potentials: Option<Vec<i64>>,
}

pub(super) fn solve(model: &FlowModel) -> Result<Allocation, SolveFault> {
    let source = model.demands.len();
    let sink = source + 1;
    let mut graph: Vec<Vec<Edge>> = (0..=sink).map(|_| Vec::new()).collect();
    let positions: Vec<_> = model
        .arcs
        .iter()
        .map(|a| add(&mut graph, a.from, a.to, a.capacity, a.unit_cost))
        .collect();
    let mut remaining = 0i128;
    for (node, &demand) in model.demands.iter().enumerate() {
        if demand < 0 {
            let supply = demand.checked_neg().ok_or(SolveFault::Overflow)?;
            add(&mut graph, source, node, supply, 0);
            remaining += i128::from(supply);
        } else if demand > 0 {
            add(&mut graph, node, sink, demand, 0);
        }
    }
    let mut price = vec![0i128; graph.len()];
    let mut distance = vec![i128::MAX; graph.len()];
    let mut parent = vec![(0usize, 0usize); graph.len()];
    let mut queue = BinaryHeap::new();
    while remaining > 0 {
        distance.fill(i128::MAX);
        distance[source] = 0;
        queue.clear();
        queue.push(Reverse((0, source)));
        while let Some(Reverse((cost, from))) = queue.pop() {
            if cost != distance[from] {
                continue;
            }
            if from == sink {
                break;
            }
            for (i, edge) in graph[from].iter().enumerate() {
                if edge.available == 0 {
                    continue;
                }
                let reduced = edge.cost + price[from] - price[edge.to];
                debug_assert!(reduced >= 0);
                let next = cost.checked_add(reduced).ok_or(SolveFault::Overflow)?;
                if next < distance[edge.to] {
                    distance[edge.to] = next;
                    parent[edge.to] = (from, i);
                    queue.push(Reverse((next, edge.to)));
                }
            }
        }
        let limit = distance[sink];
        if limit == i128::MAX {
            return Err(SolveFault::Infeasible);
        }
        // Capping even unreachable labels at the sink distance preserves
        // dual feasibility on edges entering the reachable subgraph.
        for (p, &d) in price.iter_mut().zip(&distance) {
            *p = p.checked_add(d.min(limit)).ok_or(SolveFault::Overflow)?;
        }
        let mut count = i64::MAX;
        let mut node = sink;
        while node != source {
            let (from, i) = parent[node];
            count = count.min(graph[from][i].available);
            node = from;
        }
        node = sink;
        while node != source {
            let (from, i) = parent[node];
            let reverse = graph[from][i].reverse;
            graph[from][i].available -= count;
            graph[node][reverse].available += count;
            node = from;
        }
        remaining -= i128::from(count);
    }

    let mut flows = Vec::with_capacity(positions.len());
    let mut objective = 0i128;
    for (arc, i) in model.arcs.iter().zip(positions) {
        let flow = arc.capacity - graph[arc.from][i].available;
        flows.push(flow);
        objective = objective
            .checked_add(i128::from(flow) * i128::from(arc.unit_cost))
            .ok_or(SolveFault::Overflow)?;
    }
    // A wider dual can fall back to the independent residual cycle check.
    let potentials = price[..source]
        .iter()
        .map(|&p| i64::try_from(p).ok())
        .collect();
    Ok(Allocation {
        flows,
        objective,
        potentials,
    })
}

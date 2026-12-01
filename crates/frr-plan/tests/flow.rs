use frr_core::{Digest, money::Currency};
use frr_plan::check::flow::{FlowArc, FlowFault, FlowModel, FlowUnit, ResidualStep, check_flow};

fn arc(from: usize, to: usize, capacity: i64, unit_cost: i64) -> FlowArc {
    FlowArc {
        from,
        to,
        capacity,
        unit_cost,
    }
}

fn model(demands: &[i64], arcs: Vec<FlowArc>) -> FlowModel {
    FlowModel {
        context: Digest::hash(b"empty fixture"),
        unit: FlowUnit::Cars,
        currency: Currency::Usd,
        demands: demands.to_vec(),
        arcs,
    }
}

#[test]
fn four_node_optimum_and_reverse_arc_improvement() {
    let m = model(
        &[-3, 0, 0, 3],
        vec![
            arc(0, 1, 2, 1),
            arc(1, 3, 2, 1),
            arc(0, 2, 3, 1),
            arc(2, 3, 3, 4),
        ],
    );
    let optimum = [2, 2, 1, 1];
    let receipt = check_flow(&m, m.digest(), &optimum, 9, None).unwrap();
    assert_eq!(
        check_flow(&m, m.digest(), &optimum, 9, Some(&[0, 1, 1, 5])),
        Ok(receipt)
    );
    assert!(matches!(
        check_flow(&m, m.digest(), &optimum, 9, Some(&[0; 4])),
        Err(FlowFault::ReducedCost(_))
    ));
    let Err(FlowFault::ImprovingCycle(cycle)) = check_flow(&m, m.digest(), &[1, 1, 2, 2], 12, None)
    else {
        panic!("feasible but suboptimal flow accepted")
    };
    // The witness must itself be a closed, improving residual walk.
    let edges: Vec<_> = cycle
        .iter()
        .map(|step| {
            let a = m.arcs[step.arc];
            if step.reverse {
                (a.to, a.from, -a.unit_cost)
            } else {
                (a.from, a.to, a.unit_cost)
            }
        })
        .collect();
    assert_eq!(edges.len(), 4);
    for (i, edge) in edges.iter().enumerate() {
        assert_eq!(edge.1, edges[(i + 1) % edges.len()].0);
    }
    assert_eq!(edges.iter().map(|edge| edge.2).sum::<i64>(), -3);
}

#[test]
fn omitted_columns_units_and_context_change_the_checked_model() {
    let mut m = model(&[-1, 1], vec![arc(0, 1, 1, 10)]);
    let first = m.digest();
    assert!(check_flow(&m, first, &[1], 10, None).is_ok());
    m.arcs.push(arc(0, 1, 1, 4));
    assert_eq!(
        check_flow(&m, first, &[1], 10, None),
        Err(FlowFault::ModelMismatch)
    );
    assert!(matches!(
        check_flow(&m, m.digest(), &[1, 0], 10, None),
        Err(FlowFault::ImprovingCycle(_))
    ));
    let mut millimetres = m.clone();
    millimetres.unit = FlowUnit::Millimetres;
    assert_ne!(millimetres.digest(), m.digest());
    let mut other = m.clone();
    other.context = Digest::hash(b"another timetable");
    assert_ne!(other.digest(), m.digest());
}

#[test]
fn malformed_or_infeasible_flows_are_rejected_before_optimality() {
    let mut m = model(&[-2, 2], vec![arc(0, 1, 2, 7)]);
    assert_eq!(
        check_flow(&m, m.digest(), &[], 0, None),
        Err(FlowFault::FlowCount)
    );
    assert_eq!(
        check_flow(&m, m.digest(), &[1], 7, None),
        Err(FlowFault::Balance {
            node: 0,
            actual: -1
        })
    );
    for value in [-1, 3] {
        assert_eq!(
            check_flow(&m, m.digest(), &[value], 14, None),
            Err(FlowFault::Capacity { arc: 0 })
        );
    }
    assert_eq!(
        check_flow(&m, m.digest(), &[2], 13, None),
        Err(FlowFault::Objective { actual: 14 })
    );
    m.arcs[0].to = 2;
    assert_eq!(
        check_flow(&m, m.digest(), &[2], 14, None),
        Err(FlowFault::Endpoint { arc: 0 })
    );
}

#[test]
fn disconnected_negative_self_loop_and_widened_objective() {
    let m = model(
        &[-2, 2, 0],
        vec![arc(0, 1, 2, i64::MAX), arc(2, 2, 1, i64::MIN)],
    );
    let wide = i128::from(i64::MAX) * 2;
    assert_eq!(
        check_flow(&m, m.digest(), &[2, 0], wide, None),
        Err(FlowFault::ImprovingCycle(vec![ResidualStep {
            arc: 1,
            reverse: false
        }]))
    );
    assert!(check_flow(&m, m.digest(), &[2, 1], wide + i128::from(i64::MIN), None).is_ok());
}

#[test]
fn residual_checker_agrees_with_exhaustive_integer_optima() {
    // Includes parallel paths, ties, signed costs, saturated arcs and cycles.
    for seed in 0..32i64 {
        let mut arcs = vec![
            arc(0, 1, 2, 1),
            arc(1, 2, 2, 1),
            arc(0, 2, 2, 1),
            arc(2, 0, 2, 1),
        ];
        for (i, a) in arcs.iter_mut().enumerate() {
            a.unit_cost = ((seed >> i) % 4) - 1;
        }
        let m = model(&[-1, 0, 1], arcs);
        let mut feasible = Vec::new();
        for a in 0..=2 {
            for c in 0..=2 {
                let d = a + c - 1;
                if (0..=2).contains(&d) {
                    let f = [a, a, c, d];
                    let cost: i128 = f
                        .iter()
                        .zip(&m.arcs)
                        .map(|(&v, e)| i128::from(v * e.unit_cost))
                        .sum();
                    feasible.push((f, cost));
                }
            }
        }
        let best = feasible.iter().map(|(_, c)| *c).min().unwrap();
        for (f, cost) in feasible {
            assert_eq!(
                check_flow(&m, m.digest(), &f, cost, None).is_ok(),
                cost == best,
                "seed {seed}, flow {f:?}"
            );
        }
    }
}

#[test]
fn offsetting_costs_can_cross_either_integer_boundary_before_the_final_total() {
    let q = i64::MAX;
    let charges: Vec<_> = (0..3).map(|i| arc(2 * i, 2 * i + 1, q, q)).collect();
    let credits: Vec<_> = (0..3).map(|i| arc(2 * i, 2 * i, q, -q)).collect();
    // Demands force all three costly transfers. Optimality saturates the
    // three rebate loops. Each subtotal exceeds i128, but they cancel.
    let demands = [-q, q, -q, q, -q, q];
    for groups in [[&charges, &credits], [&credits, &charges]] {
        let mut arcs: Vec<_> = groups.into_iter().flatten().copied().collect();
        arcs.push(arc(6, 7, 1, 17));
        let mut mixed = model(&demands, arcs);
        mixed.demands.extend([-1, 1]);
        let flows = [q, q, q, q, q, q, 1];
        let receipt = check_flow(&mixed, mixed.digest(), &flows, 17, None).unwrap();
        assert_eq!(receipt.objective, 17);
        assert_eq!(
            check_flow(&mixed, mixed.digest(), &flows, 0, None),
            Err(FlowFault::Objective { actual: 17 })
        );
    }
    for m in [model(&demands, charges), model(&[0; 6], credits)] {
        assert_eq!(
            check_flow(&m, m.digest(), &[q; 3], 0, None),
            Err(FlowFault::Overflow)
        );
    }
}

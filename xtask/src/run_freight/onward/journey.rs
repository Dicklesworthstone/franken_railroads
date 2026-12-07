//! Compile finite itinerary dependencies into physical transfer layers.
//! A terminal's entire FIFO work pool belongs to one layer: later discoveries
//! cannot insert earlier work and rewrite readiness already used by dispatch.
use super::*;
use frr_core::key::YardId;

pub(super) struct Journey {
    pub layers: Vec<Vec<EntityKey>>,
    pub continuations: Vec<Continuation>,
    /// Every physically covered root, including a superseded original. Its
    /// planned delivery must never stand in for an unexecuted final leg.
    pub covered: Vec<(Digest, Tick)>,
}

pub(super) struct Continuation {
    pub trip: CheckedTrip,
    pub leg: usize,
    pub service: TrainServiceBinding,
    pub inbound: EntityKey,
    pub activated: Tick,
    pub layer: usize,
}

fn assign_layer(
    layers: &mut BTreeMap<EntityKey, usize>,
    train: EntityKey,
    layer: usize,
) -> Result<(), String> {
    if let Some(&old) = layers.get(&train) {
        if old != layer {
            return Err(format!(
                "onward journey has cyclic or inconsistent stages for train {}: stage {old} and stage {layer}",
                train.serial()
            ));
        }
    } else {
        layers.insert(train, layer);
    }
    Ok(())
}

fn assign_pool(
    incoming: &BTreeSet<YardId>,
    pools: &mut BTreeMap<YardId, usize>,
    yard: YardId,
    layer: usize,
) -> Result<(), String> {
    if incoming.contains(&yard) {
        return Err(format!(
            "onward terminal yard {} reuses an incoming FIFO handling pool",
            yard.get()
        ));
    }
    if let Some(&old) = pools.get(&yard) {
        if old != layer {
            return Err(format!(
                "onward terminal yard {} spans inbound stages {old} and {layer}; its FIFO work must be compiled together",
                yard.get()
            ));
        }
    } else {
        pools.insert(yard, layer);
    }
    Ok(())
}

impl Journey {
    pub(super) fn new(
        physical: &physical::Prepared,
        selections: &[Selection],
        dated: &DatedGraph,
    ) -> Result<Self, String> {
        let mut bindings = BTreeMap::new();
        let mut declared = BTreeSet::new();
        for service in &physical.onward {
            let binding = service.binding(dated)?;
            if !declared.insert(binding.train)
                || bindings
                    .insert(
                        (binding.run, binding.board_at_stop, binding.set_out_at_stop),
                        binding,
                    )
                    .is_some()
            {
                return Err("onward journey has duplicate physical service bindings".into());
            }
        }
        let binding_for = |trip: &CheckedTrip, leg: usize| {
            let witness = trip.witnesses.get(leg).ok_or_else(|| {
                format!(
                    "onward journey car {} is missing the witness for leg {leg}",
                    trip.trip.car.serial()
                )
            })?;
            let movement = dated.movements.get(witness.movement).ok_or_else(|| {
                format!(
                    "onward journey car {} leg {leg} names an absent dated movement",
                    trip.trip.car.serial()
                )
            })?;
            bindings.get(&segment(movement)).copied().ok_or_else(|| {
                format!(
                    "onward journey car {} has no physical service for leg {leg}",
                    trip.trip.car.serial()
                )
            })
        };
        let mut roots = BTreeMap::new();
        let mut covered = BTreeMap::<Digest, Tick>::new();
        for selected in selections {
            // Initial and replacement selections arrive in activation order.
            // Only the last per car supplies the remaining execution chain.
            roots.insert(selected.trip.trip.car, selected);
            covered
                .entry(selected.trip.receipt.itinerary)
                .and_modify(|at| *at = (*at).min(selected.activated))
                .or_insert(selected.activated);
        }
        let mut by_train = BTreeMap::new();
        let mut continuations = Vec::new();
        for root in roots.into_values() {
            if root.leg >= root.trip.trip.legs.len()
                || root.trip.witnesses.len() != root.trip.trip.legs.len()
            {
                return Err(format!(
                    "onward journey car {} has an invalid root leg {}",
                    root.trip.trip.car.serial(),
                    root.leg
                ));
            }
            if binding_for(&root.trip, root.leg)? != root.service {
                return Err(format!(
                    "onward journey car {} root service differs from its checked itinerary",
                    root.trip.trip.car.serial()
                ));
            }
            assign_layer(&mut by_train, root.service.train, 0)?;
            let mut inbound = root.service.train;
            let mut visited = BTreeSet::from([inbound]);
            for leg in root.leg + 1..root.trip.trip.legs.len() {
                let service = binding_for(&root.trip, leg)?;
                if !visited.insert(service.train) {
                    return Err(format!(
                        "onward journey car {} revisits train {} at leg {leg}; physical service cycles are unsupported",
                        root.trip.trip.car.serial(),
                        service.train.serial()
                    ));
                }
                let layer = leg - root.leg;
                assign_layer(&mut by_train, service.train, layer)?;
                continuations.push(Continuation {
                    trip: root.trip.clone(),
                    leg,
                    service,
                    inbound,
                    activated: root.activated,
                    layer,
                });
                inbound = service.train;
            }
        }
        // Background services still run with their real parked consists,
        // exactly as they did before journeys gained further transfer legs.
        for train in declared {
            by_train.entry(train).or_insert(0);
        }
        let incoming = physical.jobs.iter().map(|job| job.yard).collect();
        let mut pools = BTreeMap::new();
        for job in &physical.deferred_jobs {
            let layer = by_train.get(&job.train).copied().ok_or_else(|| {
                format!(
                    "deferred terminal job has no physical stage for train {}",
                    job.train.serial()
                )
            })?;
            assign_pool(&incoming, &mut pools, job.yard, layer)?;
        }
        let mut layers = by_train
            .values()
            .max()
            .map_or_else(Vec::new, |&last| vec![Vec::new(); last + 1]);
        for (train, layer) in by_train {
            layers[layer].push(train);
        }
        continuations.sort_unstable_by_key(|row| {
            (
                row.layer,
                row.service.run,
                row.service.board_at_stop,
                row.service.set_out_at_stop,
                row.service.train,
                row.trip.trip.car,
                row.leg,
            )
        });
        Ok(Self {
            layers,
            continuations,
            covered: covered.into_iter().collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_train_requires_one_stage_across_all_cars() {
        let train = physical::key(2, 3).unwrap();
        let mut layers = BTreeMap::new();
        assign_layer(&mut layers, train, 1).unwrap();
        assign_layer(&mut layers, train, 1).unwrap();
        assert_eq!(layers.len(), 1);
        let before = layers.clone();
        let error = assign_layer(&mut layers, train, 0).unwrap_err();
        assert!(error.contains("stage 1 and stage 0"), "{error}");
        assert_eq!(
            layers, before,
            "a conflict must not change the admitted stage"
        );
    }

    #[test]
    fn a_fifo_pool_can_share_a_stage_but_cannot_rewrite_an_earlier_stage() {
        let initial = BTreeSet::from([YardId::new(2)]);
        let mut pools = BTreeMap::new();
        assign_pool(&initial, &mut pools, YardId::new(3), 0).unwrap();
        assign_pool(&initial, &mut pools, YardId::new(3), 0).unwrap();
        let before = pools.clone();
        let error = assign_pool(&initial, &mut pools, YardId::new(3), 1).unwrap_err();
        assert!(error.contains("spans inbound stages 0 and 1"), "{error}");
        assert_eq!(pools, before);
        let error = assign_pool(&initial, &mut pools, YardId::new(2), 0).unwrap_err();
        assert!(
            error.contains("reuses an incoming FIFO handling pool"),
            "{error}"
        );
        assert_eq!(pools, before);
    }
}

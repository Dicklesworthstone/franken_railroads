//! Compile the complete declared transfer graph into physical service stages.
//! A terminal's entire FIFO work pool belongs to one stage: later discoveries
//! cannot insert earlier work and rewrite readiness already used by dispatch.
use super::*;
use frr_core::{key::YardId, service::ServiceRun};

pub(super) struct Journey {
    pub layers: Vec<Vec<EntityKey>>,
    stages: BTreeMap<EntityKey, usize>,
    bindings: BTreeMap<(ServiceRun, u16, u16), TrainServiceBinding>,
    pub continuations: Vec<Continuation>,
    /// Every issued root, including superseded originals and replacements.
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
    pub(super) fn new(physical: &physical::Prepared, dated: &DatedGraph) -> Result<Self, String> {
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
        // Stage every declared alternative before any recovery choice exists.
        // Otherwise an unused rescue could already have run as stage-zero
        // background traffic when a later missed transfer is discovered.
        let mut predecessors = declared
            .iter()
            .map(|&train| (train, BTreeSet::new()))
            .collect::<BTreeMap<_, _>>();
        for transfer in &dated.transfers {
            let inbound = dated
                .movements
                .get(transfer.inbound)
                .ok_or("onward transfer has no inbound dated movement")?;
            let outbound = dated
                .movements
                .get(transfer.outbound)
                .ok_or("onward transfer has no outbound dated movement")?;
            if let (Some(before), Some(after)) = (
                bindings.get(&segment(inbound)),
                bindings.get(&segment(outbound)),
            ) {
                predecessors
                    .get_mut(&after.train)
                    .expect("declared outbound train")
                    .insert(before.train);
            }
        }
        let mut stages = BTreeMap::new();
        while stages.len() < declared.len() {
            let mut progress = false;
            for (&train, before) in &predecessors {
                if stages.contains_key(&train)
                    || before.iter().any(|parent| !stages.contains_key(parent))
                {
                    continue;
                }
                let layer = before
                    .iter()
                    .map(|parent| stages[parent] + 1)
                    .max()
                    .unwrap_or(0);
                assign_layer(&mut stages, train, layer)?;
                progress = true;
            }
            if !progress {
                return Err("onward declared physical transfer graph contains a cycle".into());
            }
        }
        let incoming = physical.jobs.iter().map(|job| job.yard).collect();
        let mut pools = BTreeMap::new();
        for job in &physical.deferred_jobs {
            let layer = stages.get(&job.train).copied().ok_or_else(|| {
                format!(
                    "deferred terminal job has no physical stage for train {}",
                    job.train.serial()
                )
            })?;
            assign_pool(&incoming, &mut pools, job.yard, layer)?;
        }
        let mut layers = stages
            .values()
            .max()
            .map_or_else(Vec::new, |&last| vec![Vec::new(); last + 1]);
        for (&train, &layer) in &stages {
            layers[layer].push(train);
        }
        Ok(Self {
            layers,
            stages,
            bindings,
            continuations: Vec::new(),
            covered: Vec::new(),
        })
    }

    pub(super) fn stage(&self, train: EntityKey) -> Result<usize, String> {
        self.stages.get(&train).copied().ok_or_else(|| {
            format!(
                "onward train {} has no declared physical stage",
                train.serial()
            )
        })
    }

    pub(super) fn binding(
        &self,
        trip: &CheckedTrip,
        leg: usize,
        dated: &DatedGraph,
    ) -> Result<TrainServiceBinding, String> {
        let movement = trip
            .witnesses
            .get(leg)
            .and_then(|witness| dated.movements.get(witness.movement))
            .ok_or("onward itinerary witness has no dated movement")?;
        self.bindings
            .get(&segment(movement))
            .copied()
            .ok_or_else(|| {
                format!(
                    "onward journey car {} has no physical service for leg {leg}",
                    trip.trip.car.serial()
                )
            })
    }

    pub(super) fn incoming(
        &self,
        physical: &physical::Prepared,
        movement: &CarryingLeg,
    ) -> Result<TrainServiceBinding, String> {
        self.bindings
            .get(&segment(movement))
            .or_else(|| physical.bindings.get(&segment(movement)))
            .copied()
            .ok_or("onward inbound physical binding is absent".into())
    }

    /// Preserve every issued root. A superseded root's carried prefix remains
    /// observable; its missed leg naturally prevents the old suffix executing.
    pub(super) fn include(&mut self, root: &Selection, dated: &DatedGraph) -> Result<(), String> {
        if root.leg >= root.trip.trip.legs.len()
            || root.trip.witnesses.len() != root.trip.trip.legs.len()
            || self.binding(&root.trip, root.leg, dated)? != root.service
        {
            return Err("onward root differs from its checked itinerary".into());
        }
        if self
            .covered
            .iter()
            .any(|&(id, _)| id == root.trip.receipt.itinerary)
        {
            return Ok(());
        }
        self.covered
            .push((root.trip.receipt.itinerary, root.activated));
        self.covered.sort_unstable();
        let mut inbound = root.service.train;
        let mut previous = self.stage(inbound)?;
        let mut visited = BTreeSet::from([inbound]);
        for leg in root.leg + 1..root.trip.trip.legs.len() {
            let service = self.binding(&root.trip, leg, dated)?;
            let layer = self.stage(service.train)?;
            if !visited.insert(service.train) || layer <= previous {
                return Err(
                    "onward itinerary revisits or reverses a declared physical stage".into(),
                );
            }
            self.continuations.push(Continuation {
                trip: root.trip.clone(),
                leg,
                service,
                inbound,
                activated: root.activated,
                layer,
            });
            inbound = service.train;
            previous = layer;
        }
        self.continuations.sort_unstable_by_key(|row| {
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
        Ok(())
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

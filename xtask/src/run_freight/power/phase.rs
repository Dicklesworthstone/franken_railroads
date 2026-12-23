//! Carry a named fleet across the empty/loaded car-state boundary.
//!
//! The loaded replay uses the empty replay's committed release locations and
//! turnaround clocks. A second, independent allocation check still starts at
//! the original authored locations and includes every issued duty.

use super::*;
use frr_kernel::movement::{LocomotiveState, MovementStage};
use frr_net_schema::AnchorId;

pub(crate) struct PhaseCards {
    pub(crate) empty: Value,
    pub(crate) loaded: Value,
}

/// Validate the whole card before dropping unissued empty services. Their
/// declarations must remain valid even though they reserve no locomotive.
pub(crate) fn split_empty_card(
    value: &Value,
    declared_empty: &BTreeMap<EntityKey, (u32, u32)>,
    selected_empty: &BTreeSet<EntityKey>,
    loaded_trains: &BTreeSet<EntityKey>,
    yards: &[YardAnchorBinding],
) -> Result<PhaseCards, String> {
    let card: Card =
        serde_json::from_value(value.clone()).map_err(|e| format!("freight power card: {e}"))?;
    let empty_trains: BTreeSet<_> = declared_empty.keys().copied().collect();
    if !selected_empty.is_subset(&empty_trains) || !empty_trains.is_disjoint(loaded_trains) {
        return Err("freight power phases contain unknown or repeated trains".into());
    }
    validate_units(&card.units, yards)?;
    let all_trains: BTreeSet<_> = empty_trains.union(loaded_trains).copied().collect();
    let mut duties = BTreeMap::new();
    for duty in &card.duties {
        let train = key(2, duty.train)?;
        if !all_trains.contains(&train) || duties.insert(train, duty).is_some() {
            return Err("freight power has unknown or repeated train duties".into());
        }
        if duty.locomotives == 0 || duty.powered == 0 || duty.powered > duty.locomotives {
            return Err("freight power duty requires a positive powered complement".into());
        }
        if declared_empty
            .get(&train)
            .is_some_and(|counts| *counts != (duty.locomotives, duty.powered))
        {
            return Err("freight power empty duty differs from its physical complement".into());
        }
    }
    if duties.len() != all_trains.len() {
        return Err("freight power needs a duty for every declared empty and loaded train".into());
    }
    if let Some(assignments) = &card.assignments {
        let mut assigned = BTreeSet::new();
        for row in assignments {
            let train = key(2, row.train)?;
            let duty = duties
                .get(&train)
                .ok_or("freight power assignment names an unknown train")?;
            if !assigned.insert(train) {
                return Err("freight power has duplicate train assignments".into());
            }
            if row.units.len() != duty.locomotives as usize
                || row.units.iter().filter(|unit| unit.powered).count() != duty.powered as usize
            {
                return Err("freight power assignment differs from the declared complement".into());
            }
            let mut used = BTreeSet::new();
            for unit in &row.units {
                let locomotive = key(7, unit.locomotive)?;
                if !used.insert(locomotive)
                    || !card.units.iter().any(|entry| entry.id == unit.locomotive)
                {
                    return Err(
                        "freight power assignment names an unknown or repeated locomotive".into(),
                    );
                }
            }
        }
    }
    let subset = |trains: &BTreeSet<EntityKey>| -> Result<Value, String> {
        let mut subset = card.clone();
        subset
            .duties
            .retain(|duty| trains.iter().any(|train| train.serial() == duty.train));
        if let Some(rows) = &mut subset.assignments {
            rows.retain(|row| trains.iter().any(|train| train.serial() == row.train));
        }
        serde_json::to_value(subset).map_err(|e| format!("freight power phase card: {e}"))
    };
    Ok(PhaseCards {
        empty: subset(selected_empty)?,
        loaded: subset(loaded_trains)?,
    })
}

fn validate_units(
    units: &[Unit],
    yards: &[YardAnchorBinding],
) -> Result<BTreeMap<u32, AnchorId>, String> {
    let mut anchors = BTreeMap::new();
    let mut distinct = BTreeSet::new();
    for yard in yards {
        if anchors.insert(yard.yard.get(), yard.anchor).is_some() || !distinct.insert(yard.anchor) {
            return Err("freight power yard mappings must be one-to-one".into());
        }
    }
    let unit_mass = ShortlinePerformance::load()
        .map_err(|e| format!("freight power force model: {e}"))?
        .vehicle_mass_kg(VehicleClass::Locomotive);
    let mut seen = BTreeSet::new();
    for unit in units {
        if !seen.insert(key(7, unit.id)?)
            || unit.mass_kg != unit_mass.get()
            || unit.length_mm == 0
            || !anchors.contains_key(&unit.yard)
        {
            return Err("freight power has a repeated, invalid or unlocated locomotive".into());
        }
    }
    Ok(anchors)
}

#[derive(Clone)]
pub(crate) struct Continuation {
    declared: Vec<Unit>,
    plan: PowerPlan,
    state: BTreeMap<EntityKey, LocomotiveState>,
    yards: BTreeMap<u32, AnchorId>,
    released_at: Option<Tick>,
    source: Digest,
}

impl Continuation {
    /// Construct the handoff only after the guarded replay has actually
    /// finished, including the final rear clearance of every issued duty.
    pub(crate) fn from_replay(
        value: &Value,
        plan: &PowerPlan,
        replay: &MovementReplay,
        yards: &[YardAnchorBinding],
    ) -> Result<Self, String> {
        let card: Card = serde_json::from_value(value.clone())
            .map_err(|e| format!("freight power card: {e}"))?;
        let anchors = validate_units(&card.units, yards)?;
        let checked =
            check_power(plan).map_err(|e| format!("freight power empty allocation: {e}"))?;
        if replay.report().pending != 0 || card.units.len() != checked.plan().fleet.len() {
            return Err(
                "freight power continuation needs the complete guarded empty replay".into(),
            );
        }
        for declared in &card.units {
            let unit = checked
                .unit(key(7, declared.id)?)
                .ok_or("freight power continuation lost a declared locomotive")?;
            if unit.carrier.get() != declared.carrier
                || unit.at != anchors[&declared.yard]
                || unit.available_at != Tick::new(declared.available_ms)
                || unit.serviceable != declared.serviceable
                || unit.mass != Kg::new(declared.mass_kg)
                || unit.length != Mm::new(declared.length_mm)
            {
                return Err("freight power continuation changed the original fleet".into());
            }
        }
        let state = Self::committed_state(&checked, replay)?;
        let mut declared = card.units;
        declared.sort_unstable_by_key(|unit| unit.id);
        Ok(Self {
            declared,
            plan: checked.plan().clone(),
            state,
            yards: anchors,
            released_at: checked
                .plan()
                .duties
                .iter()
                .map(|duty| duty.occupied.end)
                .max(),
            source: replay.script_digest(),
        })
    }

    /// Keep the original fleet and every duty for the next complete-journey
    /// check. A unit idle throughout this phase retains its last actual train.
    pub(in crate::run_freight) fn advance(
        &self,
        plan: &PowerPlan,
        replay: &MovementReplay,
    ) -> Result<Self, String> {
        self.check(plan)?;
        let checked = check_power(plan).map_err(|e| format!("freight power continuation: {e}"))?;
        let mut next = self.clone();
        next.state = Self::committed_state(&checked, replay)?;
        for unit in next.state.values_mut() {
            if unit.last_train.is_none() {
                unit.last_train = self.last_train(unit.locomotive);
            }
        }
        next.plan.duties.extend_from_slice(&plan.duties);
        next.plan.assignments.extend_from_slice(&plan.assignments);
        next.released_at = next.plan.duties.iter().map(|duty| duty.occupied.end).max();
        next.source = replay.script_digest();
        Ok(next)
    }

    fn committed_state(
        checked: &frr_plan::power::CheckedPower,
        replay: &MovementReplay,
    ) -> Result<BTreeMap<EntityKey, LocomotiveState>, String> {
        let mut observed = BTreeMap::<EntityKey, (Option<Tick>, Option<Tick>)>::new();
        for (event, movement) in replay.observations() {
            if checked.duty(movement.train).is_none() {
                return Err("freight power continuation observed an undeclared empty duty".into());
            }
            let bounds = observed.entry(movement.train).or_default();
            if movement.stage == MovementStage::Enter && movement.step == 0 {
                bounds.0 = Some(event.t);
            }
            if movement.stage == MovementStage::RearClear {
                bounds.1 = Some(bounds.1.map_or(event.t, |at| at.max(event.t)));
            }
        }
        for duty in &checked.plan().duties {
            if observed.get(&duty.train)
                != Some(&(Some(duty.occupied.start), Some(duty.occupied.end)))
            {
                return Err(
                    "freight power continuation lacks actual entry or rear clearance".into(),
                );
            }
        }
        let actual = replay
            .power_state()
            .map_err(|e| format!("freight power empty custody: {e}"))?
            .ok_or("freight power continuation has no guarded fleet")?;
        let state: BTreeMap<_, _> = actual.iter().map(|unit| (unit.locomotive, *unit)).collect();
        let mut expected: BTreeMap<_, _> = checked
            .fleet()
            .map(|unit| {
                (
                    unit.locomotive,
                    LocomotiveState {
                        locomotive: unit.locomotive,
                        at: unit.at,
                        available_at: unit.available_at,
                        train: None,
                        last_train: None,
                    },
                )
            })
            .collect();
        let mut order: Vec<_> = checked.plan().duties.iter().collect();
        order.sort_unstable_by_key(|duty| (duty.occupied.start, duty.train));
        for duty in order {
            let available = duty
                .occupied
                .end
                .checked_add(duty.turnaround)
                .map_err(|_| "freight power turnaround overflow")?;
            for usage in &checked
                .assignment(duty.train)
                .ok_or("freight power continuation lost an assignment")?
                .units
            {
                let unit = expected
                    .get_mut(&usage.locomotive)
                    .ok_or("freight power continuation lost a locomotive")?;
                unit.at = duty.to;
                unit.available_at = available;
                unit.last_train = Some(duty.train);
            }
        }
        if state.len() != actual.len() || state != expected {
            return Err(
                "freight power continuation differs from committed locomotive releases".into(),
            );
        }
        Ok(state)
    }

    fn fleet(&self) -> Vec<PowerUnit> {
        self.plan
            .fleet
            .iter()
            .map(|unit| PowerUnit {
                at: self.state[&unit.locomotive].at,
                available_at: self.state[&unit.locomotive].available_at,
                ..*unit
            })
            .collect()
    }

    pub(super) fn rebase(
        &self,
        units: &[Unit],
        yards: &[YardAnchorBinding],
    ) -> Result<Vec<PowerUnit>, String> {
        let mut declared = units.to_vec();
        declared.sort_unstable_by_key(|unit| unit.id);
        if declared != self.declared
            || yards
                .iter()
                .any(|yard| self.yards.get(&yard.yard.get()) != Some(&yard.anchor))
        {
            return Err(
                "freight power continuation cannot reset the authored fleet or yards".into(),
            );
        }
        // Unused units may remain at empty-only yards absent from the loaded
        // route. Their typed release anchors are still part of the same fleet.
        Ok(self.fleet())
    }

    pub(super) fn check(&self, loaded: &PowerPlan) -> Result<(), String> {
        let mut fleet = loaded.fleet.clone();
        fleet.sort_unstable_by_key(|unit| unit.locomotive);
        if fleet != self.fleet()
            || loaded.duties.iter().any(|duty| {
                self.released_at
                    .is_some_and(|released| duty.occupied.start < released)
            })
        {
            return Err(
                "freight power loaded phase does not follow the actual empty release".into(),
            );
        }
        let mut complete = self.plan.clone();
        complete.duties.extend_from_slice(&loaded.duties);
        complete.assignments.extend_from_slice(&loaded.assignments);
        check_power(&complete).map_err(|e| format!("freight power complete journey: {e}"))?;
        Ok(())
    }

    pub(super) fn observe_at(&self, until: Tick) -> Result<(), String> {
        if self.released_at.is_some_and(|released| until < released) {
            return Err("freight power observer precedes the empty fleet handoff".into());
        }
        Ok(())
    }

    pub(super) fn last_train(&self, locomotive: EntityKey) -> Option<EntityKey> {
        self.state.get(&locomotive).and_then(|unit| unit.last_train)
    }

    pub(super) fn source(&self) -> Digest {
        self.source
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use frr_core::{
        key::{Sha256, SnapshotId, UnitId, YardId},
        time::{ScenarioEpoch, UtcMillis},
    };
    use frr_kernel::{
        entity::{Car, Consist, EntityRoster},
        movement::{ReplayGuards, ReplayOptions, RunStep, TrackResource, TrainRun},
    };
    use frr_net_schema::{
        GeometryVersionId, LinkBirthKey, LinkIdRegistry, LinkVersionRef, SpanRef, TrackSlot,
    };

    fn yards() -> Vec<YardAnchorBinding> {
        (1..=3)
            .map(|id| YardAnchorBinding {
                yard: YardId::new(id),
                anchor: AnchorId::new(u128::from(id)),
            })
            .collect()
    }

    fn card() -> Value {
        let mass = ShortlinePerformance::load()
            .unwrap()
            .vehicle_mass_kg(VehicleClass::Locomotive)
            .get();
        json!({
            "units": [
                {"id":1,"carrier":1,"yard":1,"available_ms":0,"serviceable":true,
                    "mass_kg":mass,"length_mm":2000},
                {"id":2,"carrier":1,"yard":2,"available_ms":0,"serviceable":true,
                    "mass_kg":mass,"length_mm":2000},
                {"id":3,"carrier":1,"yard":3,"available_ms":0,"serviceable":true,
                    "mass_kg":mass,"length_mm":2000}
            ],
            "duties": [
                {"train":50,"locomotives":1,"powered":1,"turnaround_ms":5000},
                {"train":1,"locomotives":1,"powered":1,"turnaround_ms":0}
            ],
            "assignments": [
                {"train":50,"units":[{"locomotive":1,"powered":true}]},
                {"train":1,"units":[{"locomotive":1,"powered":true}]}
            ],
            "wait_for_power":true
        })
    }

    fn fixture(
        train: u64,
        reverse: bool,
        start: i64,
        loaded: bool,
    ) -> (MovementScript, ReplayOptions) {
        let from = AnchorId::new(1);
        let to = AnchorId::new(2);
        let source = Digest::hash(b"power phase handoff fixture");
        let birth = LinkBirthKey::generated(
            SnapshotId(Sha256([45; 32])),
            from,
            to,
            1,
            Mm::ZERO,
            Mm::new(10_000),
        )
        .unwrap();
        let link = LinkVersionRef {
            link: LinkIdRegistry::default().mint(&birth).unwrap(),
            geometry_version: GeometryVersionId::new(source),
        };
        let resource = TrackResource {
            unit: UnitId::new_checked(1),
            span: SpanRef::linear(link, Mm::ZERO, Mm::new(10_000), TrackSlot::Main(1)).unwrap(),
            from,
            to,
        };
        let train = key(2, train).unwrap();
        let car = key(3, 1).unwrap();
        let car_mass = Kg::new(if loaded { 2_000 } else { 1_000 });
        let roster = EntityRoster::new(
            [Car {
                key: car,
                tare: Kg::new(1_000),
                load: Kg::new(if loaded { 1_000 } else { 0 }),
                length: Mm::new(1_000),
            }],
            [Consist {
                train,
                cars: vec![car],
            }],
            [],
        )
        .unwrap();
        let run = TrainRun {
            train,
            railroad: RailroadId::new_checked(1),
            steps: vec![RunStep {
                unit: resource.unit,
                from: if reverse { to } else { from },
                to: if reverse { from } else { to },
                enter: Tick::new(start),
                exit: Tick::new(start + 10_000),
                clear: Tick::new(start + 13_000),
            }],
        };
        let departures = vec![DepartureConsist {
            train,
            cars: vec![car],
            car_mass,
            car_length: Mm::new(1_000),
            locomotive_mass: ShortlinePerformance::load()
                .unwrap()
                .vehicle_mass_kg(VehicleClass::Locomotive),
            locomotive_length: Mm::new(2_000),
            speed_mm_per_s: 1_000,
        }];
        (
            MovementScript {
                input: source,
                epoch: ScenarioEpoch::new(UtcMillis::new(0), source),
                resources: vec![resource],
                roster,
                runs: vec![run],
            },
            ReplayOptions {
                departures: Some(departures),
                ..Default::default()
            },
        )
    }

    #[test]
    fn empty_partition_validates_dormant_identity_before_omitting_unissued_duties() {
        let mut supplied = card();
        supplied["duties"].as_array_mut().unwrap().push(json!({
            "train":51,"locomotives":1,"powered":1,"turnaround_ms":0
        }));
        supplied["assignments"].as_array_mut().unwrap().push(json!({
            "train":51,"units":[{"locomotive":3,"powered":true}]
        }));
        let declared =
            BTreeMap::from([(key(2, 50).unwrap(), (1, 1)), (key(2, 51).unwrap(), (1, 1))]);
        let selected = BTreeSet::from([key(2, 50).unwrap()]);
        let loaded = BTreeSet::from([key(2, 1).unwrap()]);
        let split = split_empty_card(&supplied, &declared, &selected, &loaded, &yards()).unwrap();
        assert_eq!(split.empty["duties"].as_array().unwrap().len(), 1);
        assert_eq!(split.empty["duties"][0]["train"], 50);
        assert_eq!(split.loaded["duties"][0]["train"], 1);
        for mutant in 0..5 {
            let mut invalid = supplied.clone();
            match mutant {
                0 => invalid["assignments"][2]["units"][0]["locomotive"] = json!(999),
                1 => invalid["duties"][2]["train"] = json!(50),
                2 => invalid["duties"][2]["powered"] = json!(0),
                3 => invalid["units"][2]["yard"] = json!(999),
                _ => invalid["assignments"][2]["train"] = json!(999),
            }
            assert!(
                split_empty_card(&invalid, &declared, &selected, &loaded, &yards()).is_err(),
                "dormant declaration mutant {mutant} escaped validation"
            );
        }
        eprintln!("unissued empty duties reserve no unit but retain complete identity validation");
    }

    #[test]
    fn actual_empty_releases_feed_loaded_turnaround_fifo_custody_and_resume() {
        let supplied = card();
        let empty_counts = BTreeMap::from([(key(2, 50).unwrap(), (1, 1))]);
        let loaded_counts = BTreeMap::from([(key(2, 1).unwrap(), (1, 1))]);
        let split = split_empty_card(
            &supplied,
            &empty_counts,
            &BTreeSet::from([key(2, 50).unwrap()]),
            &BTreeSet::from([key(2, 1).unwrap()]),
            &yards(),
        )
        .unwrap();
        let (empty, empty_options) = fixture(50, false, 0, false);
        let empty_plan = bind(
            &split.empty,
            &empty,
            empty_options.departures.as_ref().unwrap(),
            &empty_counts,
            &yards(),
            empty.input,
        )
        .unwrap();
        let mut replay = MovementReplay::with_guards(
            empty,
            empty_options,
            ReplayGuards {
                power: Some(empty_plan.clone()),
                ..Default::default()
            },
        )
        .unwrap();
        replay.run_until(Tick::new(12_999), 100).unwrap();
        assert!(Continuation::from_replay(&split.empty, &empty_plan, &replay, &yards()).is_err());
        replay.run(100).unwrap();
        let prior =
            Continuation::from_replay(&split.empty, &empty_plan, &replay, &yards()).unwrap();
        let (loaded, options) = fixture(1, true, 18_000, true);
        // Yard 3 is irrelevant to the loaded route, but its unused unit must
        // survive the handoff without an invented move or a second fleet.
        let loaded_yards = &yards()[..2];
        let plan = bind_with_prior(
            &split.loaded,
            &loaded,
            options.departures.as_ref().unwrap(),
            &loaded_counts,
            loaded_yards,
            loaded.input,
            Some(&prior),
        )
        .unwrap();
        assert_eq!(plan.fleet[0].at, AnchorId::new(2));
        assert_eq!(plan.fleet[0].available_at, Tick::new(18_000));
        assert_eq!(plan.fleet[2].at, AnchorId::new(3));
        let guards = ReplayGuards {
            power: Some(plan.clone()),
            ..Default::default()
        };
        let mut loaded_replay =
            MovementReplay::with_guards(loaded.clone(), options.clone(), guards.clone()).unwrap();
        assert!(report_with_prior(&loaded_replay, &plan, Tick::new(12_999), Some(&prior)).is_err());
        let ready =
            report_with_prior(&loaded_replay, &plan, Tick::new(13_000), Some(&prior)).unwrap();
        assert_eq!(ready["fleet"][0]["last_train"], "50");
        assert_eq!(ready["fleet"][0]["status"], "unavailable");
        loaded_replay.run_until(Tick::new(18_000), 100).unwrap();
        let moving =
            report_with_prior(&loaded_replay, &plan, Tick::new(18_000), Some(&prior)).unwrap();
        assert_eq!(moving["fleet"][0]["train"], "1");
        assert_eq!(moving["fleet"][0]["last_train"], "50");
        let checkpoint = loaded_replay.checkpoint();
        let mut resumed = MovementReplay::restore_with_guards(
            loaded.clone(),
            options.clone(),
            guards,
            checkpoint.bytes(),
            checkpoint.digest(),
        )
        .unwrap();
        assert_eq!(loaded_replay.run(100).unwrap(), resumed.run(100).unwrap());
        assert_eq!(
            loaded_replay.checkpoint().bytes(),
            resumed.checkpoint().bytes()
        );
        let released = report_with_prior(&resumed, &plan, Tick::new(31_000), Some(&prior)).unwrap();
        assert_eq!(released["fleet"][0]["last_train"], "1");
        assert_eq!(released["fleet"][0]["at_anchor"], format!("{:032x}", 1));

        let mut fifo = split.loaded.clone();
        fifo["assignments"] = Value::Null;
        let allocated = bind_with_prior(
            &fifo,
            &loaded,
            options.departures.as_ref().unwrap(),
            &loaded_counts,
            loaded_yards,
            loaded.input,
            Some(&prior),
        )
        .unwrap();
        assert_eq!(
            allocated.assignments[0].units[0].locomotive,
            key(7, 2).unwrap()
        );

        let mut incoming = loaded.clone();
        incoming.runs.clear();
        let mut dispatch = Dispatch::new_with_prior(
            &split.loaded,
            &incoming,
            &[],
            &BTreeMap::new(),
            &loaded_counts,
            loaded_yards,
            Some(&prior),
        )
        .unwrap()
        .unwrap();
        let mut requested = plan.duties[0];
        requested.occupied.start = Tick::new(13_000);
        requested.occupied.end = Tick::new(26_000);
        assert_eq!(dispatch.earliest(&requested).unwrap(), Tick::new(18_000));
        dispatch.reserve(plan.duties[0]).unwrap();
        assert_eq!(
            dispatch
                .finish(
                    &loaded,
                    options.departures.as_ref().unwrap(),
                    &loaded_counts,
                    loaded_yards,
                )
                .unwrap(),
            plan
        );

        for mutant in 0..3 {
            let mut invalid_card = split.loaded.clone();
            let mut invalid_run = loaded.clone();
            match mutant {
                0 => invalid_card["units"][0]["yard"] = json!(2),
                1 => {
                    for step in &mut invalid_run.runs[0].steps {
                        step.enter = Tick::new(step.enter.get() - 1);
                        step.exit = Tick::new(step.exit.get() - 1);
                        step.clear = Tick::new(step.clear.get() - 1);
                    }
                }
                _ => {
                    let step = &mut invalid_run.runs[0].steps[0];
                    std::mem::swap(&mut step.from, &mut step.to);
                }
            }
            assert!(
                bind_with_prior(
                    &invalid_card,
                    &invalid_run,
                    options.departures.as_ref().unwrap(),
                    &loaded_counts,
                    loaded_yards,
                    loaded.input,
                    Some(&prior),
                )
                .is_err(),
                "fleet reset, premature reuse or teleport mutant {mutant} was accepted"
            );
        }
        let mut reset = plan.clone();
        reset.fleet[0].available_at = Tick::ZERO;
        assert!(prior.check(&reset).is_err());
        eprintln!(
            "actual empty custody, turnaround, FIFO age, original-location union checks and prefix resume remain intact across loading"
        );
    }
}

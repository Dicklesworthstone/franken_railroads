//! Canonical fuel inputs, committed stocks and quantity facts.
use super::*;
use frr_core::key::EntityKindRegistry;

const TAG: &[u8] = b"frr-kernel/physical-fuel-state/v1\0";
fn count(out: &mut Vec<u8>, n: usize) {
    out.extend_from_slice(&(n as u64).to_be_bytes());
}
fn text(out: &mut Vec<u8>, value: &str) {
    count(out, value.len());
    out.extend_from_slice(value.as_bytes());
}

pub(super) fn write_plan(out: &mut Vec<u8>, plan: &FuelPlan) {
    text(out, &plan.rates.id);
    out.extend_from_slice(&plan.rates.version.to_be_bytes());
    for rate in plan.rates.ml_per_hour {
        out.extend_from_slice(&rate.to_be_bytes());
    }
    count(out, plan.tanks.len());
    for row in &plan.tanks {
        out.extend_from_slice(&row.locomotive.to_bytes());
        out.extend_from_slice(&row.capacity_ml.to_be_bytes());
        out.extend_from_slice(&row.opening_ml.to_be_bytes());
    }
    count(out, plan.pads.len());
    for row in &plan.pads {
        out.extend_from_slice(&row.id.to_be_bytes());
        out.extend_from_slice(&row.at.to_bytes());
        out.extend_from_slice(&row.capacity_ml.to_be_bytes());
        out.extend_from_slice(&row.opening_ml.to_be_bytes());
    }
    count(out, plan.supplies.len());
    for row in &plan.supplies {
        out.extend_from_slice(&row.id.to_be_bytes());
        out.extend_from_slice(&row.pad.to_be_bytes());
        out.extend_from_slice(&row.at.to_bytes());
        out.extend_from_slice(&row.millilitres.to_be_bytes());
    }
    count(out, plan.refuels.len());
    for row in &plan.refuels {
        out.extend_from_slice(&row.id.to_be_bytes());
        out.extend_from_slice(&row.pad.to_be_bytes());
        out.extend_from_slice(&row.locomotive.to_bytes());
        out.extend_from_slice(&row.at.to_bytes());
        out.extend_from_slice(&row.millilitres.to_be_bytes());
    }
    count(out, plan.notches.len());
    for row in &plan.notches {
        out.extend_from_slice(&row.train.to_bytes());
        out.push(row.notch);
    }
    count(out, plan.meter_at.len());
    for at in &plan.meter_at {
        out.extend_from_slice(&at.to_bytes());
    }
    // Keep legacy no-continuation input bytes unchanged. The tagged suffix
    // binds the exact prior checkpoint, rather than only equal stock totals.
    if let Some(prior) = &plan.continuation {
        out.extend_from_slice(b"frr-kernel/physical-fuel-continuation/v1\0");
        out.extend_from_slice(&prior.through.to_bytes());
        out.extend_from_slice(prior.epoch.as_bytes());
        out.extend_from_slice(prior.source.as_bytes());
        out.extend_from_slice(prior.checkpoint.as_bytes());
        let state = encode(&prior.initial());
        count(out, state.len());
        out.extend_from_slice(&state);
        count(out, prior.positions.len());
        for (locomotive, at, available) in &prior.positions {
            out.extend_from_slice(&locomotive.to_bytes());
            out.extend_from_slice(&at.to_bytes());
            out.extend_from_slice(&available.to_bytes());
        }
        for identities in [&prior.supplies, &prior.refuels] {
            count(out, identities.len());
            for id in identities {
                out.extend_from_slice(&id.to_be_bytes());
            }
        }
    }
}

pub(super) fn encode(state: &FuelRuntime) -> Vec<u8> {
    let mut out = TAG.to_vec();
    count(&mut out, state.tanks.len());
    for tank in &state.tanks {
        out.extend_from_slice(&tank.stock.locomotive.to_bytes());
        out.extend_from_slice(&tank.stock.millilitres.to_be_bytes());
        out.extend_from_slice(&tank.stock.remainder.to_be_bytes());
        out.push(u8::from(tank.active.is_some()));
        if let Some(row) = tank.active {
            out.extend_from_slice(&row.train.to_bytes());
            out.extend_from_slice(&row.unit.to_bytes());
            for at in [row.from, row.through, row.exit] {
                out.extend_from_slice(&at.to_bytes());
            }
            out.extend_from_slice(&row.entered_by.to_bytes());
            out.push(row.notch);
        }
    }
    count(&mut out, state.pads.len());
    for row in &state.pads {
        out.extend_from_slice(&row.id.to_be_bytes());
        out.extend_from_slice(&row.millilitres.to_be_bytes());
    }
    out
}

pub(super) fn decode(plan: &BoundFuel, bytes: &[u8]) -> Result<FuelRuntime, MovementError> {
    let mut r = Reader(bytes);
    if r.take(TAG.len())? != TAG || r.count()? != plan.plan.tanks.len() {
        return Err(MovementError::Snapshot);
    }
    let registry = EntityKindRegistry::built_in().map_err(|_| MovementError::Snapshot)?;
    let mut state = plan.initial();
    for tank in &mut state.tanks {
        if EntityKey::from_bytes(r.take(8)?, registry).map_err(|_| MovementError::Snapshot)?
            != tank.stock.locomotive
        {
            return Err(MovementError::Snapshot);
        }
        tank.stock.millilitres = r.u64()?;
        tank.stock.remainder = r.u64()?;
        if tank.stock.millilitres > tank.stock.capacity_ml
            || tank.stock.remainder >= FUEL_DENOMINATOR
            || u128::from(tank.stock.remainder)
                > u128::from(tank.stock.millilitres) * u128::from(FUEL_DENOMINATOR)
        {
            return Err(MovementError::Snapshot);
        }
        tank.active = match r.byte()? {
            0 => None,
            1 => {
                let train = EntityKey::from_bytes(r.take(8)?, registry)
                    .map_err(|_| MovementError::Snapshot)?;
                let unit = UnitId::from_bytes(r.take(4)?).map_err(|_| MovementError::Snapshot)?;
                let from = r.tick()?;
                let through = r.tick()?;
                let exit = r.tick()?;
                let entered_by = EventKey::from_bytes(r.take(35)?, registry)
                    .map_err(|_| MovementError::Snapshot)?;
                let notch = r.byte()?;
                if from >= exit
                    || through < from
                    || through >= exit
                    || notch > 8
                    || plan.notches.get(&train) != Some(&notch)
                    || !plan
                        .powered
                        .get(&train)
                        .is_some_and(|units| units.contains(&tank.stock.locomotive))
                    || entered_by.t != from
                    || entered_by.target != train
                    || entered_by.origin != train
                    || entered_by.phase != Phase::Movement
                {
                    return Err(MovementError::Snapshot);
                }
                check_stock(
                    &tank.stock,
                    train,
                    unit,
                    plan.plan.rates.ml_per_hour[usize::from(notch)],
                    elapsed(through, exit)?,
                )
                .map_err(|_| MovementError::Snapshot)?;
                Some(Traversal {
                    train,
                    unit,
                    from,
                    through,
                    exit,
                    entered_by,
                    notch,
                })
            }
            _ => return Err(MovementError::Snapshot),
        };
    }
    if r.count()? != state.pads.len() {
        return Err(MovementError::Snapshot);
    }
    for pad in &mut state.pads {
        if r.u32()? != pad.id {
            return Err(MovementError::Snapshot);
        }
        pad.millilitres = r.u64()?;
        if pad.millilitres > pad.capacity_ml {
            return Err(MovementError::Snapshot);
        }
    }
    if !r.0.is_empty() || encode(&state) != bytes {
        return Err(MovementError::Snapshot);
    }
    Ok(state)
}

pub(super) fn event(row: &FuelEvent) -> Vec<u8> {
    let mut out = b"frr-kernel/physical-fuel-quantity/v1\0".to_vec();
    out.extend_from_slice(&row.committed_by.to_bytes());
    match &row.kind {
        FuelEventKind::Acquired {
            supply,
            pad,
            millilitres,
        } => {
            out.push(0);
            out.extend_from_slice(&supply.to_be_bytes());
            out.extend_from_slice(&pad.to_be_bytes());
            out.extend_from_slice(&millilitres.to_be_bytes());
        }
        FuelEventKind::Refuelled {
            refuel,
            pad,
            locomotive,
            millilitres,
        } => {
            out.push(1);
            out.extend_from_slice(&refuel.to_be_bytes());
            out.extend_from_slice(&pad.to_be_bytes());
            out.extend_from_slice(&locomotive.to_bytes());
            out.extend_from_slice(&millilitres.to_be_bytes());
        }
        FuelEventKind::Consumed {
            locomotive,
            train,
            unit,
            interval,
            millilitres,
            notch,
            rate_id,
            rate_version,
            ml_per_hour,
            light_engine,
        } => {
            out.push(2);
            out.extend_from_slice(&locomotive.to_bytes());
            out.extend_from_slice(&train.to_bytes());
            out.extend_from_slice(&unit.to_bytes());
            out.extend_from_slice(&interval.start.to_bytes());
            out.extend_from_slice(&interval.end.to_bytes());
            out.extend_from_slice(&millilitres.to_be_bytes());
            out.push(*notch);
            text(&mut out, rate_id);
            out.extend_from_slice(&rate_version.to_be_bytes());
            out.extend_from_slice(&ml_per_hour.to_be_bytes());
            out.push(u8::from(*light_engine));
        }
    }
    out
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], MovementError> {
        let (field, rest) = self
            .0
            .split_at_checked(count)
            .ok_or(MovementError::Snapshot)?;
        self.0 = rest;
        Ok(field)
    }
    fn fixed<const N: usize>(&mut self) -> Result<[u8; N], MovementError> {
        self.take(N)?
            .try_into()
            .map_err(|_| MovementError::Snapshot)
    }
    fn byte(&mut self) -> Result<u8, MovementError> {
        Ok(self.fixed::<1>()?[0])
    }
    fn u32(&mut self) -> Result<u32, MovementError> {
        Ok(u32::from_be_bytes(self.fixed()?))
    }
    fn u64(&mut self) -> Result<u64, MovementError> {
        Ok(u64::from_be_bytes(self.fixed()?))
    }
    fn count(&mut self) -> Result<usize, MovementError> {
        usize::try_from(self.u64()?).map_err(|_| MovementError::Snapshot)
    }
    fn tick(&mut self) -> Result<Tick, MovementError> {
        Ok(Tick::new(i64::from_be_bytes(self.fixed()?)))
    }
}

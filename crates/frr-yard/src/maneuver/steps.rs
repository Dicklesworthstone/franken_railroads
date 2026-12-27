//! The single cut-level transition used at proposal and at execution.
use super::*;
use ManeuverRefusal::*;

impl StepFacts<'_> {
    pub(super) fn limits(&self, track: TrackId) -> Limits {
        self.rules.limits.get(&track).copied().unwrap_or_default()
    }

    pub(super) fn length(&self, order: &[EntityKey]) -> Option<u64> {
        order.iter().try_fold(0_u64, |sum, key| {
            let mm = match key.kind().code() {
                3 => self.yard.admitted_mm.get(key)?,
                7 => self.rules.engines_mm.get(key)?,
                _ => return None,
            };
            sum.checked_add(*mm)
        })
    }

    pub(super) fn fit(
        &self,
        track: TrackId,
        order: &[EntityKey],
        setback: u64,
        step: u16,
    ) -> Result<(), ManeuverRefusal> {
        let road = self.roads.get(&track).ok_or(NoEscape { step })?;
        let parked = self.standing(track).ok_or(NoEscape { step })?;
        let needed = self
            .length(order)
            .and_then(|n| n.checked_add(self.length(parked)?))
            .and_then(|n| n.checked_add(setback));
        if setback < self.limits(track).foul_mm || needed.is_none_or(|n| n > road.clear_mm) {
            return Err(Fouls { step });
        }
        Ok(())
    }

    fn reserved(&self, track: TrackId, finish: Tick, step: u16) -> Result<(), ManeuverRefusal> {
        let from = self.time();
        let requested = self
            .requested
            .get(&track)
            .is_some_and(|rows| rows.iter().any(|&(a, b)| a <= from && finish <= b));
        let granted = self.rules.authorities.get(&track).is_some_and(|rows| {
            rows.iter().any(|a| {
                a.from <= from && finish <= a.to && self.grants.get(&track) == Some(&a.grant)
            })
        });
        if !requested || !granted {
            return Err(Unreserved { step, track });
        }
        if self.unavailable.contains(&track) {
            return Err(NoEscape { step });
        }
        Ok(())
    }

    fn lead_open(&self, lead: LeadId, finish: Tick) -> bool {
        self.yard.lead_available(lead, self.time())
            && !self
                .yard
                .work
                .outages
                .iter()
                .any(|o| o.lead == lead && o.from < finish && self.time() < o.to)
    }

    fn connection(
        &self,
        path: &[PathElem],
        enter: TrackEnd,
        target: TrackId,
        finish: Tick,
        step: u16,
    ) -> Result<TrackEnd, ManeuverRefusal> {
        let from = self.formation().on;
        let invalid = NoEscape { step };
        if from == target
            || path.first() != Some(&PathElem::Track(from))
            || path.last() != Some(&PathElem::Track(target))
            || path.len() < 3
        {
            return Err(invalid);
        }
        let mut matches = self
            .rules
            .routes
            .iter()
            .filter(|r| r.path == path && r.enter == enter);
        let exit = matches.next().ok_or(invalid)?.exit;
        if matches.next().is_some() || self.progress.exit.is_some_and(|end| end != exit) {
            return Err(invalid);
        }
        let mut first = None;
        let mut last = None;
        for elem in &path[1..path.len() - 1] {
            match *elem {
                PathElem::Lead(lead) if self.lead_open(lead, finish) => {
                    first.get_or_insert(lead);
                    last = Some(lead);
                }
                PathElem::Switch(id) if !self.switches_out.contains(&id) => (),
                _ => return Err(invalid),
            }
        }
        if !self.roads[&from]
            .access
            .contains(&(exit, first.ok_or(invalid)?))
            || !self
                .roads
                .get(&target)
                .ok_or(invalid)?
                .access
                .contains(&(enter, last.ok_or(invalid)?))
        {
            return Err(invalid);
        }
        Ok(exit)
    }

    fn travel(
        &self,
        path: &[PathElem],
        mode: MoveMode,
        enter: TrackEnd,
        clear: ClearPoint,
        step: u16,
        next: &mut Progress,
    ) -> Result<(), ManeuverRefusal> {
        let target = clear.track;
        let exit = self.connection(path, enter, target, next.time, step)?;
        let f = &mut next.formation;
        let forward = exit == f.head_toward;
        let powered = match mode {
            MoveMode::Pull => forward,
            MoveMode::Shove { protection } => {
                if !self.rules.protections.contains(&protection) {
                    return Err(NoEscape { step });
                }
                !forward
            }
        };
        let engine = if powered {
            f.order.first()
        } else {
            f.order.last()
        };
        if engine.is_none_or(|k| !self.rules.engines_mm.contains_key(k)) {
            return Err(LocomotiveWrongSide { step });
        }
        self.reserved(target, next.time, step)?;
        self.fit(target, &f.order, clear.foul_mm, step)?;
        f.on = target;
        f.head_toward = if forward { other(enter) } else { enter };
        next.exit = (!self.standing[&target].is_empty()).then_some(enter);
        next.transfer = None;
        Ok(())
    }

    fn runaround(
        &self,
        via: TrackId,
        declared: u64,
        step: u16,
        next: &mut Progress,
    ) -> Result<(), ManeuverRefusal> {
        let f = &mut next.formation;
        let invalid = NoEscape { step };
        let bypass = self.rules.runarounds.get(&(f.on, via)).ok_or(invalid)?;
        let road = self.roads.get(&via).ok_or(invalid)?;
        if via == f.on
            || !self.standing[&via].is_empty()
            || ![f.on, via].iter().all(|track| {
                self.roads[track]
                    .access
                    .iter()
                    .any(|&(_, l)| l == bypass.lead)
            })
            || !self.lead_open(bypass.lead, next.time)
            || bypass
                .switches
                .iter()
                .any(|s| self.switches_out.contains(s))
        {
            return Err(invalid);
        }
        let is_engine = |k: &EntityKey| k.kind().code() == 7;
        let front = f.order.first().is_some_and(is_engine);
        let end = f.order.last().is_some_and(is_engine);
        if front == end {
            return Err(LocomotiveWrongSide { step });
        }
        let cars = if front {
            &f.order[1..]
        } else {
            &f.order[..f.order.len() - 1]
        };
        if cars.iter().any(is_engine) || cars.is_empty() {
            return Err(LocomotiveWrongSide { step });
        }
        let length = self.length(cars).ok_or(Fouls { step })?;
        let available = road
            .clear_mm
            .checked_sub(self.limits(via).foul_mm)
            .ok_or(Fouls { step })?;
        if length > available {
            return Err(RunaroundTooShort {
                step,
                short_mm: length - available,
            });
        }
        if length != declared {
            return Err(invalid);
        }
        self.coupling_allowed(f.on, step)?;
        self.reserved(via, next.time, step)?;
        if front {
            f.order.rotate_left(1);
        } else {
            f.order.rotate_right(1);
        }
        next.transfer = None;
        Ok(())
    }

    fn coupling_allowed(&self, track: TrackId, step: u16) -> Result<(), ManeuverRefusal> {
        let limits = self.limits(track);
        if limits.coupling_prohibited
            || limits
                .tangent
                .is_some_and(|(actual, minimum)| actual < minimum)
        {
            return Err(Fouls { step });
        }
        Ok(())
    }

    fn uncouple(
        &self,
        split: u16,
        track: TrackId,
        step: u16,
        change: &mut Change,
    ) -> Result<(), ManeuverRefusal> {
        let invalid = NoEscape { step };
        let p = &mut change.progress;
        let f = &mut p.formation;
        let split = usize::from(split);
        if track != f.on || split == 0 || split >= f.order.len() {
            return Err(invalid);
        }
        self.coupling_allowed(track, step)?;
        self.reserved(track, p.time, step)?;
        let (head, tail) = f.order.split_at(split);
        let powered = |keys: &[EntityKey]| keys.iter().any(|k| k.kind().code() == 7);
        let accessible = |end: TrackEnd| {
            p.exit.is_none_or(|side| side == end)
                && self.roads[&track].access.iter().any(|&(e, _)| e == end)
        };
        let (keep, leave, exit) = if powered(head) && accessible(f.head_toward) {
            (head, tail, f.head_toward)
        } else if powered(tail) && accessible(other(f.head_toward)) {
            (tail, head, other(f.head_toward))
        } else {
            return Err(invalid);
        };
        let mut cars = leave.to_vec();
        if f.head_toward == TrackEnd::B {
            cars.reverse();
        }
        let mut parked = self.standing[&track].clone();
        if exit == TrackEnd::A {
            parked.splice(..0, cars.iter().copied());
        } else {
            parked.extend_from_slice(&cars);
        }
        f.order = keep.to_vec();
        p.exit = Some(exit);
        p.transfer = Some(Transfer {
            kind: Operation::Spot,
            track,
            cars,
        });
        change.standing = Some((track, parked));
        Ok(())
    }

    fn couple(
        &self,
        target: CutId,
        at: TrackEnd,
        step: u16,
        change: &mut Change,
    ) -> Result<(), ManeuverRefusal> {
        let invalid = NoEscape { step };
        let p = &mut change.progress;
        let f = &mut p.formation;
        let track = f.on;
        let cars = self.rules.cuts.get(&target).ok_or(invalid)?;
        let mut parked = self.standing[&track].clone();
        if cars.is_empty()
            || p.exit != Some(at)
            || f.order.len().saturating_add(cars.len()) > usize::from(u16::MAX)
            || self
                .secured
                .iter()
                .any(|cut| self.rules.cuts[cut].iter().any(|car| cars.contains(car)))
        {
            return Err(invalid);
        }
        self.coupling_allowed(track, step)?;
        self.reserved(track, p.time, step)?;
        match at {
            TrackEnd::A if parked.starts_with(cars) => {
                parked.drain(..cars.len());
            }
            TrackEnd::B if parked.ends_with(cars) => parked.truncate(parked.len() - cars.len()),
            _ => return Err(invalid),
        }
        let mut ordered = cars.clone();
        if f.head_toward == TrackEnd::B {
            ordered.reverse();
        }
        if f.head_toward == at {
            f.order.extend(ordered);
        } else {
            f.order.splice(..0, ordered);
        }
        p.exit = (!parked.is_empty()).then_some(at);
        p.transfer = Some(Transfer {
            kind: Operation::Pull,
            track,
            cars: cars.clone(),
        });
        change.standing = Some((track, parked));
        Ok(())
    }

    fn service(
        &self,
        kind: Operation,
        track: TrackId,
        cars: &[EntityKey],
        step: u16,
        next: &mut Progress,
    ) -> Result<(), ManeuverRefusal> {
        let transfer = next.transfer.take().ok_or(NoEscape { step })?;
        if transfer.kind != kind
            || transfer.track != track
            || transfer.cars != cars
            || cars.iter().any(|car| car.kind().code() != 3)
        {
            return Err(NoEscape { step });
        }
        self.reserved(track, next.time, step)?;
        self.coupling_allowed(track, step)
    }

    fn secure(
        &self,
        cut: CutId,
        set: bool,
        step: u16,
        change: &mut Change,
    ) -> Result<(), ManeuverRefusal> {
        let invalid = NoEscape { step };
        let cars = self.rules.cuts.get(&cut).ok_or(invalid)?;
        let row = &self.standing[&self.formation().on];
        if cars.is_empty()
            || !row.windows(cars.len()).any(|w| w == cars)
            || self.secured.contains(&cut) == set
        {
            return Err(invalid);
        }
        change.secure = Some((cut, set));
        Ok(())
    }

    pub(super) fn evaluate(&self, step: u16) -> Result<Change, ManeuverRefusal> {
        let invalid = NoEscape { step };
        let index = usize::from(step);
        let action = self.witness.steps.get(index).ok_or(invalid)?;
        let on = self.formation().on;
        if index != self.progress.index
            || self.unavailable.contains(&on)
            || self
                .observed
                .as_ref()
                .is_some_and(|(time, f)| *time != self.time() || f != self.formation())
        {
            return Err(invalid);
        }
        let (kind, count) = action.units();
        let rate = self.rules.rates.get(&kind).ok_or(invalid)?;
        if matches!(kind, Operation::Move | Operation::Runaround)
            && (rate.moves == 0 || !rate.powered)
        {
            return Err(invalid);
        }
        let mut next = self.progress.clone();
        next.index += 1;
        next.time = next.work.charge(rate, count, self.time()).ok_or(invalid)?;
        if next.time.checked_sub(self.rules.depart).is_err() {
            return Err(invalid);
        }
        // A reservation covers occupancy through withdrawal, including
        // intervening switching work. The initial track is already held.
        if self.progress.arrived {
            self.reserved(on, next.time, step)?;
        }
        let mut change = Change {
            progress: next,
            standing: None,
            secure: None,
        };
        match action {
            ManeuverStep::Move {
                path,
                mode,
                enter,
                clear,
            } => {
                self.travel(path, *mode, *enter, *clear, step, &mut change.progress)?;
                change.progress.arrived = true;
            }
            ManeuverStep::Runaround { via, cut_mm } => {
                self.runaround(*via, *cut_mm, step, &mut change.progress)?
            }
            ManeuverStep::Couple { target, at } => self.couple(*target, *at, step, &mut change)?,
            ManeuverStep::Uncouple { after, leave_on } => {
                self.uncouple(*after, *leave_on, step, &mut change)?
            }
            ManeuverStep::Spot { cars, track } | ManeuverStep::Pull { cars, track } => {
                self.service(kind, *track, cars, step, &mut change.progress)?
            }
            ManeuverStep::Secure { cut } | ManeuverStep::Release { cut } => {
                self.secure(*cut, kind == Operation::Secure, step, &mut change)?
            }
        }
        let result = &change.progress;
        if result.index == self.witness.steps.len()
            && (result.formation != self.witness.end || result.work != self.witness.work)
        {
            return Err(invalid);
        }
        Ok(change)
    }
}

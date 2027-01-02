//! One rights and enforcement predicate for preview, serialized acquisition
//! and actual use. The physical ledger supplies capacity and ownership.
use super::*;
use frr_net_schema::SignalPresentation;

fn path<'a>(train: &'a TrainAtUnit, units: &[UnitId]) -> Result<&'a [PathStep], PrivateReason> {
    let stop = train
        .next
        .checked_add(units.len())
        .ok_or(PrivateReason::InvalidPath)?;
    let steps = train
        .movement
        .path
        .get(train.next..stop)
        .ok_or(PrivateReason::InvalidPath)?;
    if steps.is_empty() || steps.iter().map(|s| s.unit).ne(units.iter().copied()) {
        return Err(PrivateReason::InvalidPath);
    }
    Ok(steps)
}

fn rights(
    train: &TrainAtUnit,
    steps: &[PathStep],
    t: Tick,
    rules: &AuthorityRules,
) -> Result<(), PrivateReason> {
    let m = &train.movement;
    let route = steps
        .iter()
        .flat_map(|s| s.path.iter().copied())
        .collect::<Vec<_>>();
    m.leg
        .admit(AdmissionRequest {
            position: train.position,
            route: &route,
            operating_carrier: m.operating_carrier,
            commercial_carrier: m.commercial_carrier,
            action: m.action,
            traffic: &m.traffic,
            window: TickInterval {
                start: t,
                end: m.clear_by,
            },
            epoch: rules.clock.epoch,
            leg_endpoints: m.leg_endpoints,
            shipment_endpoints: m.shipment_endpoints,
        })
        .map_err(|f| PrivateReason::Rights(Box::new(f)))?;
    Ok(())
}

fn check_step(
    v: &impl AuthorityView,
    train: &TrainAtUnit,
    step: &PathStep,
    index: usize,
    rules: &AuthorityRules,
) -> Result<Option<u32>, PrivateReason> {
    use PrivateReason::*;
    let m = &train.movement;
    let id = step.unit;
    let track = rules.track(id).ok_or(AuthorityError::UnknownUnit(id))?;
    let unit = &track.unit;
    if m.class.0 == 0
        || step.path.is_empty()
        || step.path.iter().any(|p| !unit.coverage.contains(p.span))
    {
        return Err(InvalidPath);
    }
    if v.unit(id).in_window || rules.conflicts(id).any(|u| v.unit(u).in_window) {
        return Err(WorkWindow(id));
    }
    if step.dispatcher != unit.dispatcher {
        return Err(WrongDispatcher(id));
    }
    let at = v.at().t;
    let from = rules.clock.utc(at).ok_or(InvalidPath)?;
    let to = rules.clock.utc(m.clear_by).ok_or(InvalidPath)?;
    let control = unit.compile_control(from, to).map_err(|e| Control(id, e))?;
    if step.authority != control.authority {
        return Err(WrongAuthority(id));
    }
    if control.signals != SignalPresentation::None && !step.signal_clear {
        return Err(SignalHeld(id));
    }
    match control.path {
        EnforcementPath::Degraded => return Err(Control(id, ControlFault::Degraded)),
        EnforcementPath::Unresolved => return Err(Control(id, ControlFault::Unresolved)),
        EnforcementPath::Active if train.limit.is_none() => return Err(PtcLimit(id)),
        _ => {}
    }
    if train
        .limit
        .is_some_and(|l| index >= l.through || at >= l.expires)
    {
        return Err(PtcLimit(id));
    }
    let cap = v.conditions().minimum(id, at, m.class, &step.path);
    if cap == Some(0) {
        return Err(StopOrder(id));
    }
    Ok(cap)
}

fn direction(
    physical: &PhysicalAuthority,
    rules: &AuthorityRules,
    step: &PathStep,
    previous: Option<&PathStep>,
    claims: &mut BTreeMap<SegId, Direction>,
) -> Result<(), PrivateReason> {
    let Some(layout) = rules.segment(step.unit) else {
        return Ok(());
    };
    let id = layout.ends.id;
    let lock = physical
        .traffic_segment(layout)
        .ok_or(PrivateReason::WrongBinding)?
        .direction_lock;
    if lock.is_some_and(|l| l.direction != step.direction) {
        return Err(AuthorityError::OpposingDirection(id).into());
    }
    if let Some(prior) = claims.insert(id, step.direction) {
        let idx = layout
            .units
            .iter()
            .position(|&u| u == step.unit)
            .ok_or(PrivateReason::InvalidPath)?;
        let prev = match step.direction {
            Direction::Forward => idx.checked_sub(1),
            Direction::Reverse => idx.checked_add(1),
        };
        if prior != step.direction
            || prev.and_then(|i| layout.units.get(i)).copied() != previous.map(|p| p.unit)
        {
            return Err(PrivateReason::InvalidPath);
        }
    }
    Ok(())
}

fn support(
    v: &impl AuthorityView,
    train: &TrainAtUnit,
    claims: &[UnitClaim],
    own: Option<GrantId>,
) -> Result<(), PrivateReason> {
    let Some(cut) = &train.movement.cut else {
        return Ok(());
    };
    if let Some(id) = cut.receiving
        && !claims.iter().any(|c| c.unit == id && c.standing)
    {
        return Err(PrivateReason::MissingResource(id));
    }
    if let Some(id) = cut.lead
        && !claims.iter().any(|c| c.unit == id)
    {
        return Err(PrivateReason::MissingResource(id));
    }
    for key in cut.equipment() {
        if v.equipment_holder(key) != own {
            return Err(PrivateReason::ResourceClaim(key));
        }
    }
    Ok(())
}

pub(super) fn candidate(
    v: &impl AuthorityView,
    req: &AuthorityRequest,
    rules: &AuthorityRules,
) -> Result<Candidate, PrivateReason> {
    use PrivateReason::*;
    let physical = v.physical();
    if v.rule_binding() != rules.binding()
        || physical.specification_digest() != rules.empty.specification_digest()
    {
        return Err(WrongBinding);
    }
    let train = v.train(req.train).ok_or(UnknownTrain(req.train))?;
    if train.grant.is_some() {
        return Err(Busy(req.train));
    }
    let steps = path(&train, &req.units)?;
    rights(&train, steps, v.at().t, rules)?;
    let mut route = Vec::new();
    let mut caps = Vec::new();
    if v.conditions().secured(req.train.key()) {
        return Err(Securement(SecurementShortfall::AlreadySecured));
    }
    let mut directions = BTreeMap::new();
    let mut prev = None;
    for (i, step) in steps.iter().enumerate() {
        let id = step.unit;
        caps.push((id, check_step(v, &train, step, train.next + i, rules)?));
        direction(physical, rules, step, prev, &mut directions)?;
        let last = i + 1 == steps.len();
        let standing = step.stand_clear || (last && req.purpose != Purpose::Run);
        if last && req.purpose == Purpose::EnterSiding && !rules.tracks[&id].far_end() {
            return Err(InvalidPath);
        }
        route.push(UnitClaim { unit: id, standing });
        prev = Some(step);
    }
    support(v, &train, &route, None)?;
    let reservation = Reservation {
        train: req.train.key(),
        length: Mm::new(train.movement.length_mm),
        route,
        directions: directions
            .into_iter()
            .map(|(segment, direction)| DirectionClaim { segment, direction })
            .collect(),
    };
    let grant = physical.preview(reservation.clone())?;
    let mut checks = Vec::new();
    let mut clocks = BTreeMap::new();
    for (step, (_, cap)) in steps.iter().zip(&mut caps) {
        let unit = &rules.tracks[&step.unit].unit;
        if let Some(row) = v.conditions().timing.get(&(req.train, step.unit)) {
            if row.identity().0.seg != unit.timing_segment {
                return Err(PrivateReason::Timing(TimingShortfall::UnsupportedRow));
            }
            clocks.insert(step.unit, row.grant(v.at())?);
        }
        if let Some(check) = sharing(v, req.train, grant, unit, step, &train)? {
            *cap = lower(*cap, check.speed_cap());
            checks.push(check);
        }
    }
    let clearances = reservation
        .route
        .iter()
        .filter(|x| x.standing)
        .map(|x| ClearanceReservation {
            unit: x.unit,
            for_train: req.train,
            grant,
        })
        .collect::<Vec<_>>();
    let choice = GrantChoice {
        request: req.id(),
        reservation: clearances.last().copied(),
        clearances,
        caps,
    };
    Ok(Candidate {
        checks,
        clocks,
        reservation,
        choice,
    })
}

pub(super) fn entry(
    v: &impl AuthorityView,
    train: &TrainAtUnit,
    grant: GrantId,
    unit: UnitId,
    route: &[UnitClaim],
    rules: &AuthorityRules,
) -> Result<Option<u32>, PrivateReason> {
    let steps = path(train, &[unit])?;
    rights(train, steps, v.at().t, rules)?;
    support(v, train, route, Some(grant))?;
    let cap = check_step(v, train, &steps[0], train.next, rules)?;
    let mover = v
        .physical()
        .train_for(grant)
        .ok_or(PrivateReason::InvalidPath)?;
    if v.conditions().secured(mover.key()) {
        return Err(PrivateReason::Securement(
            SecurementShortfall::AlreadySecured,
        ));
    }
    if let Some((&id, _)) = v.conditions().shared.iter().find(|(_, s)| s.halted(mover)) {
        return Err(PrivateReason::Separation(
            id,
            SeparationShortfall::StopInForce,
        ));
    }
    let check = sharing(v, mover, grant, &rules.tracks[&unit].unit, &steps[0], train)?;
    Ok(lower(cap, check.and_then(|c| c.speed_cap())))
}

fn lower(a: Option<u32>, b: Option<u32>) -> Option<u32> {
    a.into_iter().chain(b).min()
}

fn sharing(
    v: &impl AuthorityView,
    train: TrainKey,
    grant: GrantId,
    unit: &AuthorityUnit,
    step: &PathStep,
    pos: &TrainAtUnit,
) -> Result<Option<SeparationCheck>, PrivateReason> {
    let id = unit.id;
    let facts = v.conditions().shared(id);
    if unit.capacity == 1 && facts.is_none() {
        return Ok(None);
    }
    let empty = SharedTrack::default();
    let track = facts.unwrap_or(&empty);
    let mover = GrantCandidate {
        train,
        grant,
        unit: id,
        direction: step.direction,
        class: pos.movement.class,
        length_mm: pos.movement.length_mm,
    };
    let mut others = Vec::new();
    for other in v.physical().holders(id).filter(|&g| g != grant) {
        let key = v
            .physical()
            .train_for(other)
            .ok_or(PrivateReason::WrongBinding)?;
        let row = v.train(key).ok_or(PrivateReason::UnknownTrain(key))?;
        let path = row
            .movement
            .path
            .iter()
            .find(|s| s.unit == id)
            .ok_or(PrivateReason::InvalidPath)?;
        others.push(GrantCandidate {
            train: key,
            grant: other,
            unit: id,
            direction: path.direction,
            class: row.movement.class,
            length_mm: row.movement.length_mm,
        });
    }
    let refuse = |s| PrivateReason::Separation(id, s);
    let check = track.check(unit, v.at(), mover, &others).map_err(refuse)?;
    // Every existing mover must also be able to stop after this grant.
    // A successful candidate cannot itself force an earlier holder to stop.
    for &other in &others {
        if track.halted(other.train) {
            continue;
        }
        let remaining = others
            .iter()
            .copied()
            .filter(|g| g.train != other.train)
            .chain([mover])
            .collect::<Vec<_>>();
        track
            .check(unit, v.at(), other, &remaining)
            .map_err(refuse)?;
    }
    Ok(Some(check))
}

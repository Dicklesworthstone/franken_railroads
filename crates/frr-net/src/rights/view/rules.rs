use super::*;
use Permission::{Conflicted, OutsideScope, Unresolved};
use Predicate as P;
use frr_net_schema::{EndpointBasis, HandoffStatus, Jurisdiction, Restriction, RightKind, TrScope};

fn temporal(status: Membership) -> Result<(), Permission> {
    match status {
        Membership::Holds => Ok(()),
        Membership::Inactive => Err(OutsideScope),
        Membership::Unresolved => Err(Unresolved),
        Membership::Conflicted => Err(Conflicted),
    }
}

pub(super) type Failed = (Predicate, Permission);

impl RightsView<'_> {
    pub(super) fn turn(&self, a: DirectedSpan, b: DirectedSpan) -> Result<(), Failed> {
        let at = self
            .station(a, false)
            .ok_or((P::PhysicalSpan, Unresolved))?;
        if self.station(b, true) != Some(at) {
            return Err((P::PhysicalTurn, OutsideScope));
        }
        let x = a.span.link().link;
        let y = b.span.link().link;
        if x == y {
            return if a.direction == b.direction && a.span.track() == b.span.track() {
                Ok(())
            } else {
                Err((P::PhysicalTurn, Unresolved))
            };
        }
        let Stop::Junction(node) = at else {
            return Err((P::PhysicalTurn, OutsideScope));
        };
        match self.turns.get(&Turn::new(node, x, y)) {
            Some(Traversability::Traversable) => Ok(()),
            Some(Traversability::Unavailable) => Err((P::PhysicalTurn, OutsideScope)),
            _ => Err((P::PhysicalTurn, Unresolved)),
        }
    }

    pub(super) fn physical_leg(
        &self,
        path: &[DirectedSpan],
        previous: Option<&Leg>,
    ) -> Result<Stop, Failed> {
        let mut last = previous.and_then(|l| l.route.last()).copied();
        for &step in path {
            let track = self
                .tracks
                .get(&step.span.link().link)
                .ok_or((P::PhysicalSpan, Unresolved))?;
            track
                .supports(step.span)
                .map_err(|reason| (P::PhysicalSpan, reason))?;
            if let Some(other) = last {
                self.turn(other, step)?
            }
            last = Some(step);
        }
        last.and_then(|s| self.station(s, false))
            .ok_or((P::PhysicalSpan, Unresolved))
    }

    fn endpoints(&self, pair: EndpointPair) -> Result<(Site, Site), Failed> {
        let at = |id| {
            self.registry
                .sites
                .get(&id)
                .copied()
                .filter(|site| self.point(site.at).is_some())
                .ok_or((P::EndpointMapping, Unresolved))
        };
        Ok((at(pair.origin)?, at(pair.destination)?))
    }

    pub(super) fn permission(
        &self,
        grant: &Grant,
        request: &Request,
        first: bool,
        last: bool,
    ) -> Result<Leg, Failed> {
        let right = &grant.right;
        let op = grant.operation.as_ref().ok_or((P::Authority, Unresolved))?;
        let operator = grant.operator().ok_or((P::Holder, Unresolved))?;
        temporal(self.validity[&right.id]).map_err(|s| (P::Validity, s))?;
        let (a, b) = self.endpoints(op.from_to)?;
        if self.point(a.at) != self.station(op.route[0], true)
            || self.point(b.at) != self.station(*op.route.last().expect("nonempty route"), false)
        {
            return Err((P::LegEndpoints, Conflicted));
        }
        // A named service and a named shipment can impose different
        // endpoint pairs. A geometrically identical industry is not a match.
        if (first && request.endpoints.origin != op.from_to.origin)
            || (last && request.endpoints.destination != op.from_to.destination)
        {
            return Err((P::LegEndpoints, OutsideScope));
        }
        let action = match request.action {
            OperatingAction::Pickup if first => OperatingAction::Pickup,
            OperatingAction::Setout if last => OperatingAction::Setout,
            OperatingAction::Interchange if last => OperatingAction::Interchange,
            _ => OperatingAction::Transit,
        };
        if matches!(
            right.kind,
            RightKind::TrackageRights {
                scope: TrScope::Overhead
            }
        ) && matches!(action, OperatingAction::Pickup | OperatingAction::Setout)
        {
            return Err((P::Local, OutsideScope));
        }
        let subject = |basis| match basis {
            EndpointBasis::OperatingLeg => (op.from_to, P::LegEndpoints),
            EndpointBasis::Shipment => (request.endpoints, P::ShipmentEndpoints),
        };
        for named in &op.endpoints {
            let (actual, reason) = subject(named.basis);
            self.endpoints(named.endpoints)?;
            if actual != named.endpoints {
                return Err((reason, OutsideScope));
            }
        }
        let mut products = false;
        let mut relation = false;
        for r in &right.restrictions {
            match r {
                Restriction::TrafficClass { allowed } => {
                    if allowed.is_empty() {
                        return Err((P::Traffic, Unresolved));
                    }
                    if !allowed.contains(&request.traffic) {
                        return Err((P::Traffic, OutsideScope));
                    }
                    products = true;
                }
                Restriction::Direction { with_increasing_s } => {
                    if op.route.iter().any(|step| {
                        (step.direction == TravelDirection::Increasing) != *with_increasing_s
                    }) {
                        return Err((P::Direction, OutsideScope));
                    }
                }
                Restriction::LocalServiceOnly { industries } => {
                    let at = match action {
                        OperatingAction::Pickup => op.from_to.origin,
                        OperatingAction::Setout => op.from_to.destination,
                        _ => return Err((P::Local, OutsideScope)),
                    };
                    if !industries.contains(&at) {
                        return Err((P::Local, OutsideScope));
                    }
                }
                Restriction::EndpointRelation {
                    basis,
                    origin,
                    destination,
                } => {
                    let (pair, reason) = subject(*basis);
                    let (from, to) = self.endpoints(pair)?;
                    if self.point(*origin).is_none() || self.point(*destination).is_none() {
                        return Err((P::EndpointMapping, Unresolved));
                    }
                    if from.at != *origin || to.at != *destination {
                        return Err((reason, OutsideScope));
                    }
                    relation = true;
                }
                Restriction::InterchangeOnly { .. } => {} // both sides checked at the change of custody
            }
        }
        if matches!(&right.kind, RightKind::TrackageRights { .. })
            && (a.country == Jurisdiction::Mx || b.country == Jurisdiction::Mx)
        {
            if !products {
                return Err((P::Traffic, Unresolved));
            }
            if !relation && op.endpoints.is_empty() {
                return Err((P::EndpointMapping, Unresolved));
            }
            let length = op.passage_length.ok_or((P::PassageLength, Unresolved))?;
            let sum = op
                .route
                .iter()
                .try_fold(0u64, |s, step| s.checked_add(step.span.length().get()));
            if sum != Some(length.get()) {
                return Err((P::PassageLength, OutsideScope));
            }
        }
        if a.country != b.country {
            let mut valid = false;
            for crossing in self.registry.borders.values() {
                let (x, y) = crossing.jurisdictions;
                if !((x == a.country && y == b.country) || (y == a.country && x == b.country)) {
                    continue;
                }
                let anchor = Stop::Junction(crossing.anchor);
                if op.route.iter().any(|&s| {
                    self.station(s, true) == Some(anchor) || self.station(s, false) == Some(anchor)
                }) && self.cut.membership(&crossing.valid.window) == Membership::Holds
                {
                    valid = true;
                    break;
                }
            }
            if !valid {
                return Err((P::Border, Unresolved));
            }
        }
        Ok(Leg {
            right: right.id,
            operator,
            commercial: op.commercial,
            route: op.route.clone(),
            from_to: op.from_to,
            when: self.cut.when,
            rule: grant.basis.rule(),
            instrument: right.instrument,
            evidence: grant.evidence,
            handoff: None,
            handoff_evidence: BTreeSet::new(),
            interswitching: Vec::new(),
            restrictions: right.restrictions.clone(),
            endpoint_constraints: op.endpoints.clone(),
            passage_length: op.passage_length,
            haulage_cost_owner: (right.kind == RightKind::Haulage).then_some(right.holder),
        })
    }

    pub(super) fn transfer(
        &self,
        request: &Request,
        previous: &Leg,
        next: &mut Leg,
        answer: &mut Answer,
    ) -> Result<(), Failed> {
        let site = previous.from_to.destination;
        let before = self
            .registry
            .right(previous.right)
            .ok_or((P::Authority, Unresolved))?;
        let after = self
            .registry
            .right(next.right)
            .ok_or((P::Authority, Unresolved))?;
        if site != next.from_to.origin {
            return Err((P::LegEndpoints, OutsideScope));
        }
        let same_service =
            previous.operator == next.operator && before.right.holder == after.right.holder;
        if same_service && previous.commercial == next.commercial {
            return Ok(());
        }
        let pair = if previous.operator != next.operator {
            [previous.operator, next.operator]
        } else if !same_service {
            [before.right.holder, after.right.holder]
        } else {
            [
                previous.commercial.ok_or((P::Custody, Unresolved))?,
                next.commercial.ok_or((P::Custody, Unresolved))?,
            ]
        };
        answer.adjacency.insert(Adjacency {
            facility: site,
            from: previous.right,
            to: next.right,
            evidence: [previous.evidence, next.evidence],
        });
        let place = self.site(site).ok_or((P::EndpointMapping, Unresolved))?;
        let mut worst = None;
        // A failed alternative cannot overrule a proved transfer. If none
        // succeeds, a known exclusion cannot erase a possible transfer.
        let mut note = |predicate, state| {
            let rank = |state| match state {
                Conflicted => 3,
                Unresolved => 2,
                OutsideScope => 1,
                Permission::Supported => 0,
            };
            if worst.is_none_or(|(_, old)| rank(state) > rank(old)) {
                worst = Some((predicate, state));
            }
        };
        let outgoing = previous.route.last().expect("nonempty").span;
        let incoming = next.route[0].span;
        'choices: for &id in self.changes.get(&place).into_iter().flatten() {
            let h = &self.registry.handoffs[&id];
            if !pair.iter().all(|p| h.parties.contains(p)) {
                continue;
            }
            answer.handoffs.insert(id);
            next.handoff_evidence.insert(h.basis);
            let HandoffStatus::Confirmed {
                custody_change,
                scope,
                valid,
                evidence,
                ..
            } = &h.status
            else {
                if let HandoffStatus::Candidate { adjacency } = h.status {
                    next.handoff_evidence.insert(adjacency);
                    note(P::Custody, Unresolved);
                }
                continue;
            };
            next.handoff_evidence.extend(evidence);
            next.handoff_evidence.insert(*custody_change);
            if let Err(state) = temporal(self.cut.membership(&valid.window)) {
                note(P::Validity, state);
                continue;
            }
            if h.facility != site
                || h.facility != next.from_to.origin
                || !scope.contains(&outgoing)
                || !scope.contains(&incoming)
                || !allows(before, id)
                || !allows(after, id)
            {
                note(P::HandoffScope, OutsideScope);
                continue;
            }
            let Some(binding) = self.registry.sites.get(&h.facility) else {
                note(P::EndpointMapping, Unresolved);
                continue;
            };
            if binding.at != h.at {
                note(P::EndpointMapping, Conflicted);
                continue;
            }
            if binding.country == Jurisdiction::Ca && h.ca_interchange.is_none() {
                note(P::CanadianHoldingPlace, Unresolved);
                continue;
            }
            let mut support = BTreeSet::from([h.basis, *custody_change]);
            support.extend(evidence);
            if let Some(cross) = h.crossing {
                let Some(border) = self.registry.borders.get(&cross) else {
                    note(P::Border, Unresolved);
                    continue;
                };
                if Stop::Junction(border.anchor) != place || border.facility != site {
                    note(P::Border, Conflicted);
                    continue;
                }
                if let Err(state) = temporal(self.cut.membership(&border.valid.window)) {
                    note(P::Border, state);
                    continue;
                }
                support.extend(&border.evidence);
            }
            support.extend(h.ca_interchange);
            // Keep failed candidate evidence for diagnosis. Only the
            // selected witness below belongs on a successful transfer.
            for g in [before, after] {
                if let Some(proof) = self.registry.switching.get(&(g.right.id, id)) {
                    next.handoff_evidence.extend(proof.evidence());
                    if let Some(order) = &proof.order {
                        next.handoff_evidence.insert(order.evidence);
                    }
                }
            }
            let mut zones = vec![];
            for (g, leg, point) in [
                (before, previous, previous.from_to.origin),
                (after, &*next, next.from_to.destination),
            ] {
                if g.right.kind != RightKind::Interswitching {
                    continue;
                }
                if binding.country != Jurisdiction::Ca {
                    note(P::HandoffScope, OutsideScope);
                    continue 'choices;
                }
                let Some(assessment) = self.registry.switching.get(&(leg.right, id)) else {
                    note(P::CanadianRadius, Unresolved);
                    continue 'choices;
                };
                let Some(holding) = h.ca_interchange else {
                    note(P::CanadianHoldingPlace, Unresolved);
                    continue 'choices;
                };
                let witness = match assessment.assess(self.cut, request, leg, holding, point) {
                    Ok(checked) => checked,
                    Err((reason, state)) => {
                        note(reason, state);
                        continue 'choices;
                    }
                };
                support.extend(assessment.evidence());
                if let Some(order) = &witness.order {
                    support.insert(order.evidence);
                    if let Rule::Determination(claim) = order.rule {
                        support.insert(claim);
                    }
                }
                zones.push(witness);
            }
            next.interswitching = zones;
            next.handoff_evidence = support;
            next.handoff = Some(id);
            return Ok(());
        }
        Err(worst.unwrap_or((P::Custody, Unresolved)))
    }
}

fn allows(grant: &Grant, id: InterchangeId) -> bool {
    grant
        .right
        .restrictions
        .iter()
        .all(|r| !matches!(r,Restriction::InterchangeOnly{at} if !at.contains(&id)))
}

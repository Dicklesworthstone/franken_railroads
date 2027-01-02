use super::*;
use frr_net_schema::Restriction;
use std::collections::VecDeque;

impl Answer {
    fn reject(
        &mut self,
        leg: usize,
        right: Option<RightId>,
        failed: rules::Failed,
        evidence: BTreeSet<ClaimId>,
    ) {
        let (predicate, state) = failed;
        let repair = match predicate {
            Predicate::Budget => "increase the operating-leg search budget",
            Predicate::PhysicalSpan | Predicate::PhysicalTurn => {
                "supply current span and turn evidence"
            }
            Predicate::CanadianHoldingPlace => {
                "supply dated connecting-line and car-holding evidence"
            }
            Predicate::CanadianRadius => "resolve the radial interval for the named service point",
            Predicate::CanadianOrder => {
                "bind the order to this shipper, point, interchange and date"
            }
            Predicate::CanadianZone => "supply the siding extent and terminal carrier track path",
            Predicate::Custody | Predicate::HandoffScope => {
                "bind the interchange, carriers, spans and custody transfer"
            }
            Predicate::EndpointMapping | Predicate::ShipmentEndpoints | Predicate::LegEndpoints => {
                "resolve the named endpoints against the instrument"
            }
            Predicate::Validity => "check the dated authority for the entire requested leg",
            Predicate::Border => "bind the crossing to a current border record",
            _ => "check the scoped operating instrument and service predicates",
        };
        self.findings.push(Finding {
            leg,
            right,
            predicate,
            state,
            evidence,
            repair,
        });
    }
    pub(super) fn unresolved(&mut self, step: usize, reason: Predicate) {
        self.reject(
            step,
            None,
            (reason, Permission::Unresolved),
            BTreeSet::new(),
        );
    }
    fn finish(mut self) -> Self {
        let has = |p| self.findings.iter().any(|f| f.state == p);
        self.permission = if has(Permission::Conflicted) {
            Permission::Conflicted
        } else if self.exhausted || self.findings.is_empty() || has(Permission::Unresolved) {
            Permission::Unresolved
        } else {
            Permission::OutsideScope
        };
        self
    }
}

fn restricted(g: &Grant) -> bool {
    g.right
        .restrictions
        .iter()
        .any(|r| matches!(r, Restriction::InterchangeOnly { .. }))
}

struct Candidate {
    at: Stop,
    path: Vec<Leg>,
}

pub(super) fn find(view: &RightsView<'_>, request: &Request) -> Answer {
    let mut result = Answer {
        origin: view.origin,
        permission: Permission::Unresolved,
        legs: vec![],
        physical: BTreeMap::new(),
        connectivity: Connectivity::Unresolved,
        physical_examined: 0,
        adjacency: BTreeSet::new(),
        handoffs: BTreeSet::new(),
        findings: vec![],
        examined: 0,
        exhausted: false,
    };
    let (Some(origin), Some(destination)) = (
        view.site(request.endpoints.origin),
        view.site(request.endpoints.destination),
    ) else {
        result.unresolved(0, Predicate::EndpointMapping);
        return result;
    };
    if request.traffic.trim().is_empty() {
        result.unresolved(0, Predicate::Traffic);
        return result;
    }
    let mut queue = VecDeque::from([Candidate {
        at: origin,
        path: Vec::new(),
    }]);
    while let Some(candidate) = queue.pop_front() {
        let previous = candidate.path.last();
        let step = candidate.path.len();
        let choices = view.starts.get(&candidate.at);
        let mut found = false;
        for (&holder, options) in choices.into_iter().flatten() {
            if previous.is_none() && holder != request.carrier {
                continue;
            }
            for &id in options {
                if candidate.path.iter().any(|leg| leg.right == id) {
                    continue;
                }
                found = true;
                if result.examined == request.budget {
                    result.exhausted = true;
                    result.reject(
                        step,
                        Some(id),
                        (Predicate::Budget, Permission::Unresolved),
                        BTreeSet::new(),
                    );
                    return result.finish();
                }
                result.examined += 1;
                let grant = &view.registry.grants[&id];
                let op = grant.operation.as_ref().expect("indexed operation");
                let evidence = BTreeSet::from([grant.evidence]);
                let end = match view.physical_leg(&op.route, previous) {
                    Ok(end) => end,
                    Err(why) => {
                        result.reject(step, Some(id), why, evidence);
                        continue;
                    }
                };
                result.physical.insert(id, op.route.clone());
                let last = end == destination;
                let mut leg = match view.permission(grant, request, previous.is_none(), last) {
                    Ok(leg) => leg,
                    Err(why) => {
                        result.reject(step, Some(id), why, evidence);
                        continue;
                    }
                };
                if let Some(prior) = previous
                    && let Err(why) = view.transfer(request, prior, &mut leg, &mut result)
                {
                    let mut support = leg.handoff_evidence;
                    support.extend([prior.evidence, leg.evidence]);
                    result.reject(step, Some(id), why, support);
                    continue;
                }
                let mut path = candidate.path.clone();
                path.push(leg);
                if last {
                    if let Some((i, l)) = path.iter().enumerate().find(|(_, leg)| {
                        view.registry.grants[&leg.right].right.kind
                            == frr_net_schema::RightKind::Interswitching
                            && !path.iter().any(|step| {
                                step.interswitching.iter().any(|w| w.right == leg.right)
                            })
                    }) {
                        result.reject(
                            i,
                            Some(l.right),
                            (Predicate::Custody, Permission::Unresolved),
                            BTreeSet::from([l.evidence]),
                        );
                        continue;
                    }
                    if request.action == OperatingAction::Interchange
                        && !path.iter().any(|l| l.handoff.is_some())
                    {
                        result.reject(
                            step,
                            Some(id),
                            (Predicate::Custody, Permission::Unresolved),
                            evidence,
                        );
                        continue;
                    }
                    if let Some(unbound) = path.iter().enumerate().find(|(i, l)| {
                        restricted(&view.registry.grants[&l.right])
                            && l.handoff.is_none()
                            && path.get(i + 1).is_none_or(|next| next.handoff.is_none())
                    }) {
                        result.reject(
                            unbound.0,
                            Some(unbound.1.right),
                            (Predicate::HandoffScope, Permission::OutsideScope),
                            BTreeSet::from([unbound.1.evidence]),
                        );
                        continue;
                    }
                    result.permission = Permission::Supported;
                    result.legs = path;
                    return result;
                }
                queue.push_back(Candidate { at: end, path });
            }
        }
        if !found {
            result.unresolved(
                step,
                if previous.is_some() {
                    Predicate::Continuation
                } else {
                    Predicate::Holder
                },
            );
        }
    }
    result.finish()
}

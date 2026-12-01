use super::{
    AdmissionRequest, AdmittedOperation, EndpointBasis, EndpointPair, OperatingAction,
    OperatingLeg, OperatingRightKind, PermissionState, RightsFinding, RightsPredicate, TrScope,
    validate_window,
};
use frr_core::time::TickInterval;

impl OperatingLeg {
    /// The same pure predicate is used before reservation and at actual entry.
    /// A rejection has no release semantics: an already occupied resource must
    /// remain held until the physical authority owner observes rear clearance.
    pub fn admit(&self, request: AdmissionRequest<'_>) -> Result<AdmittedOperation, RightsFinding> {
        let leg = &self.spec;
        let permission = self.permission.spec();
        let outside = |predicate| self.finding(predicate, PermissionState::OutsideScope);
        if request.epoch != permission.evidence.epoch {
            return Err(outside(RightsPredicate::Epoch));
        }
        let end = request
            .position
            .checked_add(request.route.len())
            .ok_or_else(|| outside(RightsPredicate::Continuation))?;
        if request.route.is_empty() || end > leg.route.len() {
            return Err(outside(RightsPredicate::Continuation));
        }
        for (actual, issued) in request.route.iter().zip(&leg.route[request.position..end]) {
            if actual.span != issued.span {
                return Err(outside(RightsPredicate::Span));
            }
            if actual.direction != issued.direction {
                return Err(outside(RightsPredicate::Direction));
            }
        }
        // An entire issued leg must occur in the permission's ordered route.
        // Checking only this request's unit would permit skipping a missing
        // middle span, reversing a later step, or joining two unrelated rights.
        if leg.route.len() > permission.route.len() {
            return Err(outside(RightsPredicate::Continuation));
        }
        if !permission
            .route
            .windows(leg.route.len())
            .any(|route| route == leg.route.as_slice())
        {
            let spans_match = permission
                .route
                .windows(leg.route.len())
                .any(|route| route.iter().zip(&leg.route).all(|(a, b)| a.span == b.span));
            return Err(outside(if spans_match {
                RightsPredicate::Direction
            } else {
                RightsPredicate::Span
            }));
        }
        if request.action != leg.action || !permission.actions.contains(&request.action) {
            return Err(outside(RightsPredicate::Action));
        }
        if matches!(
            request.action,
            OperatingAction::Pickup | OperatingAction::Setout
        ) {
            match permission.kind {
                OperatingRightKind::Trackage {
                    scope: TrScope::Overhead,
                } => {
                    return Err(outside(RightsPredicate::LocalScope));
                }
                OperatingRightKind::Trackage {
                    scope: TrScope::Unspecified,
                } => {
                    return Err(
                        self.finding(RightsPredicate::LocalScope, PermissionState::Unresolved)
                    );
                }
                _ => {}
            }
        }
        if request.traffic != leg.traffic || !permission.traffic.contains(request.traffic) {
            return Err(outside(RightsPredicate::Traffic));
        }
        if validate_window(request.window).is_err()
            || !covers(leg.window, request.window)
            || !covers(permission.valid, leg.window)
        {
            return Err(outside(RightsPredicate::Validity));
        }
        self.compare_endpoints(
            request.leg_endpoints,
            leg.leg_endpoints,
            RightsPredicate::LegEndpoints,
        )?;
        self.compare_endpoints(
            request.shipment_endpoints,
            leg.shipment_endpoints,
            RightsPredicate::ShipmentEndpoints,
        )?;
        for constraint in &permission.endpoint_constraints {
            let actual = match constraint.basis {
                EndpointBasis::OperatingLeg => request.leg_endpoints,
                EndpointBasis::Shipment => request.shipment_endpoints,
            };
            match actual {
                None => {
                    return Err(self.finding(
                        RightsPredicate::EndpointMapping(constraint.basis),
                        PermissionState::Unresolved,
                    ));
                }
                Some(endpoints) if endpoints != constraint.endpoints => {
                    return Err(outside(RightsPredicate::EndpointRelation(constraint.basis)));
                }
                Some(_) => {}
            }
        }
        if request.commercial_carrier != leg.commercial_carrier
            || leg.commercial_carrier != permission.commercial_carrier
        {
            let state = if request.commercial_carrier.is_none()
                || leg.commercial_carrier.is_none()
                || permission.commercial_carrier.is_none()
            {
                PermissionState::Unresolved
            } else {
                PermissionState::OutsideScope
            };
            return Err(self.finding(RightsPredicate::CommercialCarrier, state));
        }
        // Last by design: only after all other predicates pass can a finding
        // truthfully name an explicitly capable replacement operating carrier.
        if request.operating_carrier != leg.operating_carrier
            || leg.operating_carrier != permission.operating_carrier
        {
            let mut finding = outside(RightsPredicate::OperatingCarrier);
            // A bad issued leg needs reissuance; changing only the requested
            // operator cannot repair its mismatch with the pinned permission.
            finding.capable_carrier = (leg.operating_carrier == permission.operating_carrier)
                .then_some(permission.operating_carrier);
            return Err(finding);
        }
        Ok(AdmittedOperation {
            leg: leg.id,
            right: permission.id,
            operating_carrier: permission.operating_carrier,
            commercial_carrier: permission.commercial_carrier,
            action: request.action,
            window: request.window,
            evidence: permission.evidence,
        })
    }

    fn finding(&self, predicate: RightsPredicate, state: PermissionState) -> RightsFinding {
        RightsFinding {
            leg: self.spec.id,
            right: self.permission.spec().id,
            predicate,
            state,
            capable_carrier: None,
            evidence: self.permission.spec().evidence,
        }
    }

    fn compare_endpoints(
        &self,
        actual: Option<EndpointPair>,
        issued: Option<EndpointPair>,
        predicate: RightsPredicate,
    ) -> Result<(), RightsFinding> {
        if actual == issued {
            return Ok(());
        }
        let state = if actual.is_none() || issued.is_none() {
            PermissionState::Unresolved
        } else {
            PermissionState::OutsideScope
        };
        Err(self.finding(predicate, state))
    }
}

fn covers(outer: TickInterval, inner: TickInterval) -> bool {
    outer.start <= inner.start && inner.end <= outer.end
}

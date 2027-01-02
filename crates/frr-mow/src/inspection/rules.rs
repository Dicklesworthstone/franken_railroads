use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waiver {
    NoneDocumented(EvidenceRef),
    /// M1 will not apply the ordinary rule to an uncompiled waiver.
    Other(EvidenceRef),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackEvidence {
    pub network: TwinVersionRef,
    pub mapping: MappingVersionId,
    pub designation: Option<InspectionDesignationRef>,
    pub track_class: Option<u8>,
    pub applicable: Option<bool>,
    pub passengers: Option<bool>,
    pub hazmat_route: Option<bool>,
    pub waiver: Option<Waiver>,
    pub valid: TickInterval,
    pub basis: EvidenceRef,
    /// The information cut is distinct from the simulated operating day.
    pub as_of: UtcMillis,
}

impl TrackEvidence {
    pub fn branch(
        self,
        rules: &RailRules,
        clock: InspectionClock<'_>,
        at: Tick,
    ) -> std::result::Result<Branch, RequirementRef> {
        use RequirementRef as R;
        let day = clock.date(at).map_err(|_| R::Calendar)?;
        if !rules.operating(day, self.as_of) {
            return Err(R::PinnedRule);
        }
        if at < self.valid.start || at >= self.valid.end || self.applicable != Some(true) {
            return Err(R::Applicability);
        }
        if self.designation.is_none() {
            return Err(R::Designation);
        }
        if !matches!(self.waiver, Some(Waiver::NoneDocumented(_))) {
            return Err(R::Waiver);
        }
        match self.track_class {
            Some(4 | 5) => Ok(Branch::Earlier),
            Some(3) => match (self.passengers, self.hazmat_route) {
                (Some(true), _) | (_, Some(true)) => Ok(Branch::Earlier),
                (Some(false), Some(false)) => Ok(Branch::Longer),
                _ => Err(R::Service),
            },
            _ => Err(R::Class),
        }
    }
}

/// A proposal alone changes nothing. The owner establishes the effective
/// date after written approval and records both notices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesignationChange {
    pub prior: InspectionDesignationRef,
    pub proposed: InspectionDesignationRef,
    pub approval: Option<(Tick, EvidenceRef)>,
    pub effective: Option<(Tick, EvidenceRef)>,
    pub notice_to_fra: Option<EvidenceRef>,
    pub notice_to_employees: Option<EvidenceRef>,
}

impl DesignationChange {
    pub(super) fn in_effect(self, at: Tick) -> bool {
        matches!((self.approval,self.effective),(Some((approval,_)),Some((date,_))) if approval<=date && date<=at)
            && self.notice_to_fra.is_some()
            && self.notice_to_employees.is_some()
    }
}

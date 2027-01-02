//! Site-specific securement on a delivered or committed Rule Book cut.
//! Rule selection, equipment observations and crew eligibility are inputs
//! independent of the proposal. These functions do not infer legal rules.
use super::*;
use frr_assets::HandBrakeState;
use frr_core::{
    Blake3,
    key::{ConsistRevision, LawVersionId},
};
use frr_crew::{
    DutyProposal,
    hos::{ActivityKind, EmployeeRef, LocRef},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecurementShortfall {
    WrongCut,
    StaleProof,
    WrongGrade,
    WrongRules,
    UnsupportedSite,
    Inoperative(EntityKey),
    DuplicateMeans,
    NotEnoughBrakes,
    Alternative,
    Pipe,
    Verification,
    QualifiedCrew,
    Inadequate,
    AlreadySecured,
    ReusedProof,
    UnknownProof,
    Uncharged,
    Revision,
    IncompleteWork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecurementSite {
    Line,
    Classification,
    Repair,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YardDevice {
    pub kind: u16,
    pub rule: LawVersionId,
    pub apply_ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpecialSecurement {
    pub rule: LawVersionId,
    pub qualified: u16,
    pub minimum: u16,
}

/// Already resolved to the jurisdiction, site and service date by the
/// scenario. Other jurisdictions require their own declared synthetic rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecurementRules {
    pub versions: Vec<LawVersionId>,
    pub procedure: LawVersionId,
    pub grade_limit_ppm: u32,
    pub minimum: u16,
    pub qualified: u16,
    pub per_brake_ms: u32,
    pub verification_ms: u32,
    pub emergency_exception: Option<LawVersionId>,
    pub alternative: Option<YardDevice>,
    pub special: Option<SpecialSecurement>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleView {
    pub as_of: EventKey,
    pub site: OccupiedInterval,
    pub location: LocRef,
    pub track: SecurementSite,
    pub consist: ConsistRevision,
    pub grade: GradeEnvelope,
    pub air: AirState,
    /// Exact observations for members of this revision, including locomotives.
    pub brakes: BTreeMap<EntityKey, HandBrakeState>,
    pub qualified: BTreeSet<EmployeeRef>,
    pub device: Option<u16>,
    pub pih: bool,
    pub loaded_hazmat_tanks: u32,
    pub rules: SecurementRules,
    pub condition: Blake3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkSpec {
    pub consist: ConsistRevision,
    pub site: OccupiedInterval,
    pub location: LocRef,
    pub means: Vec<SecuringMeans>,
    pub employees: Vec<EmployeeRef>,
    pub procedure: LawVersionId,
    pub application_ms: u64,
    pub verification_ms: u32,
}
impl WorkSpec {
    pub fn duration_ms(&self) -> u64 {
        self.application_ms + u64::from(self.verification_ms)
    }
    /// A suffix must reserve the proof's exact work on every participating
    /// employee's journal at this site. The lead applies the brakes first.
    pub fn covered_by(&self, proposal: &DutyProposal, from: Tick) -> bool {
        let Some(end) = i64::try_from(self.duration_ms())
            .ok()
            .and_then(|ms| from.get().checked_add(ms))
        else {
            return false;
        };
        let check = end - i64::from(self.verification_ms);
        if self.employees.is_empty() || from < proposal.at.t {
            return false;
        }
        self.employees.iter().enumerate().all(|(index, &employee)| {
            let start = if index == 0 { from } else { Tick::new(check) };
            let mut records = proposal.suffix.iter().filter(|row| {
                row.employee == employee && row.from < Tick::new(end) && row.to > start
            });
            records.next().is_some_and(|r| {
                r.from == start
                    && r.to == Tick::new(end)
                    && r.location == self.location
                    && r.activity
                        == (ActivityKind::Securement {
                            train: self.consist.train,
                        })
            }) && records.next().is_none()
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecurementAssessment {
    pub work: WorkSpec,
    /// Compliance is scoped to the supplied rule data. A separate model
    /// may refute holding or may have no estimate at this site.
    pub compliant: bool,
    pub adequate: Option<bool>,
}

impl RuleView {
    fn requirements(&self) -> Result<(usize, usize), SecurementShortfall> {
        use SecurementShortfall::*;
        let r = &self.rules;
        if self.site.moving
            || self.site.from_mm >= self.site.to_mm
            || self.site.as_of > self.as_of
            || !matches!(self.site.holder.kind().code(), 2 | 5)
            || self.consist.train.kind().code() != 2
            || (self.site.holder.kind().code() == 2 && self.site.holder != self.consist.train)
        {
            return Err(WrongCut);
        }
        if !self.grade.support.is_reconstructed()
            || self.grade.max_grade_ppm.unsigned_abs() > r.grade_limit_ppm
        {
            return Err(WrongGrade);
        }
        if r.versions.is_empty()
            || r.versions.iter().collect::<BTreeSet<_>>().len() != r.versions.len()
            || !r.versions.contains(&r.procedure)
            || r.verification_ms == 0
            || r.per_brake_ms == 0
        {
            return Err(WrongRules);
        }
        let mut brakes = r.minimum.max(1);
        let mut people = r.qualified.max(1);
        if self.pih || self.loaded_hazmat_tanks >= 20 {
            let special = r
                .special
                .filter(|s| r.versions.contains(&s.rule))
                .ok_or(UnsupportedSite)?;
            brakes = brakes.max(special.minimum);
            people = people.max(special.qualified);
        }
        Ok((usize::from(brakes), usize::from(people)))
    }

    fn device(&self) -> Option<YardDevice> {
        let d = self.rules.alternative?;
        (self.track != SecurementSite::Line
            && self.device == Some(d.kind)
            && self.rules.versions.contains(&d.rule)
            && d.apply_ms > 0
            && !self.pih
            && self.loaded_hazmat_tanks < 20)
            .then_some(d)
    }

    fn work(
        &self,
        means: &[SecuringMeans],
        by: &[EmployeeRef],
    ) -> Result<WorkSpec, SecurementShortfall> {
        use SecurementShortfall::*;
        let (minimum, people) = self.requirements()?;
        let mut seen = BTreeSet::new();
        let mut ms = 0u64;
        for &m in means {
            let (id, claimed) = match m {
                SecuringMeans::HandBrake { car, state } if car.kind().code() == 3 => {
                    (car, Some(state))
                }
                SecuringMeans::LocomotiveHandBrake { loco } if loco.kind().code() == 7 => {
                    (loco, None)
                }
                SecuringMeans::Alternative { kind, rule } => {
                    let d = self
                        .device()
                        .filter(|d| means.len() == 1 && d.kind == kind && d.rule == rule)
                        .ok_or(Alternative)?;
                    ms = u64::from(d.apply_ms);
                    break;
                }
                _ => return Err(WrongCut),
            };
            if !seen.insert(id) {
                return Err(DuplicateMeans);
            }
            let observed = self.brakes.get(&id).copied();
            if !matches!(observed, Some(HandBrakeState::Operative { .. }))
                || (claimed.is_some() && claimed != observed)
            {
                return Err(Inoperative(id));
            }
            ms = ms
                .checked_add(u64::from(self.rules.per_brake_ms))
                .ok_or(IncompleteWork)?;
        }
        if ms == 0 || (!seen.is_empty() && seen.len() < minimum) {
            return Err(NotEnoughBrakes);
        }
        if by.len() < people
            || by.iter().collect::<BTreeSet<_>>().len() != by.len()
            || by
                .iter()
                .any(|id| id.kind().code() != 8 || !self.qualified.contains(id))
        {
            return Err(QualifiedCrew);
        }
        ms.checked_add(u64::from(self.rules.verification_ms))
            .and_then(|n| i64::try_from(n).ok())
            .ok_or(IncompleteWork)?;
        Ok(WorkSpec {
            consist: self.consist,
            site: self.site,
            location: self.location,
            means: means.to_vec(),
            employees: by.to_vec(),
            procedure: self.rules.procedure,
            application_ms: ms,
            verification_ms: self.rules.verification_ms,
        })
    }
}

/// Construct an attainable plan for the named stop. This does not attest
/// that any brake has been set, a pipe vented or a verification performed.
pub fn securement_work(
    site: &OccupiedInterval,
    consist: &ConsistRevision,
    rules: &RuleView,
) -> Option<WorkSpec> {
    if *site != rules.site || *consist != rules.consist {
        return None;
    }
    let (count, people) = rules.requirements().ok()?;
    let by = rules
        .qualified
        .iter()
        .filter(|id| id.kind().code() == 8)
        .take(people)
        .copied()
        .collect::<Vec<_>>();
    let mut means = rules
        .brakes
        .iter()
        .filter_map(|(&key, &state)| {
            if !matches!(state, HandBrakeState::Operative { .. }) {
                return None;
            }
            match key.kind().code() {
                3 => Some(SecuringMeans::HandBrake { car: key, state }),
                7 => Some(SecuringMeans::LocomotiveHandBrake { loco: key }),
                _ => None,
            }
        })
        .take(count)
        .collect::<Vec<_>>();
    if let Some(device) = rules.device()
        && (means.len() < count
            || u64::from(device.apply_ms) < u64::from(rules.rules.per_brake_ms) * count as u64)
    {
        means = vec![SecuringMeans::Alternative {
            kind: device.kind,
            rule: device.rule,
        }];
    }
    rules.work(&means, &by).ok()
}

impl SecurementProof {
    pub fn check(
        &self,
        view: &RuleView,
        at: EventKey,
    ) -> Result<SecurementAssessment, SecurementShortfall> {
        use SecurementShortfall::*;
        if self.site != view.site || self.consist != view.consist {
            return Err(WrongCut);
        }
        if self.grade != view.grade {
            return Err(WrongGrade);
        }
        if self.rules != view.rules.versions {
            return Err(WrongRules);
        }
        if view.as_of > self.committed || self.committed > at {
            return Err(StaleProof);
        }
        if self.air != view.air
            || !match self.air {
                AirState::PipeVented => true,
                AirState::ConnectedToAir { source } => matches!(source.kind().code(), 7 | 2),
                AirState::EmergencyIsolated => view
                    .rules
                    .emergency_exception
                    .is_some_and(|r| self.rules.contains(&r)),
            }
        {
            return Err(Pipe);
        }
        let v = self.verification.as_ref().ok_or(Verification)?;
        if !v.air_released_hold
            || v.procedure != view.rules.procedure
            || v.at < view.as_of
            || v.at > self.committed
        {
            return Err(Verification);
        }
        let work = view.work(&self.means, &v.by)?;
        let adequate = match self.adequacy {
            HoldingAdequacy::NotModelled => None,
            HoldingAdequacy::Modelled {
                required_n,
                provided_n,
                card,
            } => {
                if card == Blake3::from_bytes([0; 32]) || required_n == 0 {
                    return Err(Inadequate);
                }
                Some(provided_n >= required_n)
            }
        };
        Ok(SecurementAssessment {
            work,
            compliant: true,
            adequate,
        })
    }
}

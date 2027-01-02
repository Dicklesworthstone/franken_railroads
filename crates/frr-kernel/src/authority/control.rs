//! Rule compilation for a pinned validity interval. Display labels lose
//! information, especially for a warrant with automatic block protection.
use super::*;
use frr_claim::TimeBound;
use frr_core::time::UtcMillis;
use frr_net_schema::{
    AuthorityRegime, BlockProtection, Dim, Enforcement, InterlockingSchema, Known, OperatingStatus,
    SignalPresentation, Tri,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodOfOperation {
    Ctc,
    Abs,
    TrackWarrant,
    YardLimits,
    Interlocking,
    OtherDeclared(u16),
    Unresolved,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PtcTerritory {
    Equipped,
    Excepted,
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AspectClass {
    Dark,
    ThreeAspect,
    FourAspect,
}

/// No permission to operate in a degraded territory is assumed. A future
/// scoped degraded rule can supply the substitute authority (OPEN-KERN-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnforcementPath {
    Active,
    NotInstalled,
    Degraded,
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompiledControl {
    pub authority: AuthorityRegime,
    pub protection: BlockProtection,
    pub signals: SignalPresentation,
    pub interlocking: InterlockingSchema,
    pub enforcement: Enforcement,
    pub path: EnforcementPath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlFault {
    OutsideValidity,
    MissingDimension,
    Unavailable,
    Degraded,
    Unresolved,
    InvalidCapacity,
}

fn operative<T: Copy>(
    d: &Dim<T>,
    from: UtcMillis,
    to: UtcMillis,
    enforcement: bool,
) -> Result<T, ControlFault> {
    use TimeBound::*;
    let starts = match d.valid.start() {
        Exact(t) | NotAfter(t) | Between { not_after: t, .. } => t <= from,
        Unbounded { .. } => true,
        Open | NotBefore(_) => false,
    };
    let lasts = match d.valid.end() {
        Exact(t) | NotBefore(t) | Between { not_before: t, .. } => to <= t,
        Unbounded { .. } => true,
        Open | NotAfter(_) => false,
    };
    if from >= to || !starts || !lasts {
        return Err(ControlFault::OutsideValidity);
    }
    match d.status {
        OperatingStatus::InService => {}
        OperatingStatus::Degraded { .. } if enforcement => {}
        OperatingStatus::Degraded { .. } => return Err(ControlFault::Degraded),
        OperatingStatus::OutOfService | OperatingStatus::Unknown => {
            return Err(ControlFault::Unavailable);
        }
    }
    match d.value {
        Known::Known(value) => Ok(value),
        Known::Unknown => Err(ControlFault::MissingDimension),
    }
}

impl AuthorityUnit {
    /// Colours are in authority, protection, signals, interlocking, enforcement
    /// order. Ties keep the first dimension's witness.
    pub fn refresh_projection(&mut self, colours: [EvidenceColour; 5]) {
        use AuthorityRegime::*;
        let c = &self.control;
        self.method_colour = colours
            .into_iter()
            .min_by_key(|c| c.rank())
            .expect("five dimensions");
        self.method = match c.authority.value {
            Known::Known(YardLimits) => MethodOfOperation::YardLimits,
            _ if c.protection.value == Known::Known(BlockProtection::Automatic) => {
                MethodOfOperation::Abs
            }
            Known::Known(SignalIndication)
                if c.interlocking.value == Known::Known(InterlockingSchema::PlantsOnly) =>
            {
                MethodOfOperation::Interlocking
            }
            Known::Known(SignalIndication) => MethodOfOperation::Ctc,
            Known::Known(TrackWarrant) => MethodOfOperation::TrackWarrant,
            Known::Known(OtherDeclared(n)) => MethodOfOperation::OtherDeclared(n),
            _ => MethodOfOperation::Unresolved,
        };
        self.ptc = match c.enforcement.value {
            Known::Known(v) if v.ptc.installed == Tri::Yes => PtcTerritory::Equipped,
            Known::Known(v) if v.ptc.installed == Tri::No && v.ptc.approved_for.is_some() => {
                PtcTerritory::Excepted
            }
            _ => PtcTerritory::Unknown,
        };
    }

    pub fn compile_control(
        &self,
        from: UtcMillis,
        to: UtcMillis,
    ) -> Result<CompiledControl, ControlFault> {
        let c = &self.control;
        let authority = operative(&c.authority, from, to, false)?;
        let protection = operative(&c.protection, from, to, false)?;
        let signals = operative(&c.signals, from, to, false)?;
        let interlocking = operative(&c.interlocking, from, to, false)?;
        let enforcement = operative(&c.enforcement, from, to, true)?;
        #[cfg(feature = "mut-rules-from-method-projection")]
        let authority = if self.method == MethodOfOperation::Abs {
            eprintln!(
                "MUTANT_ACTIVATED: mut-rules-from-method-projection (ABS supplies authority)"
            );
            AuthorityRegime::SignalIndication
        } else {
            authority
        };
        if self.capacity == 0 || (self.capacity > 1 && authority != AuthorityRegime::YardLimits) {
            return Err(ControlFault::InvalidCapacity);
        }
        let p = enforcement.ptc;
        let path = if matches!(c.enforcement.status, OperatingStatus::Degraded { .. }) {
            EnforcementPath::Degraded
        } else {
            match (p.installed, p.operational) {
                (Tri::Yes, Tri::Yes) if p.approved_for.is_some() => EnforcementPath::Active,
                (Tri::Yes, Tri::No) => EnforcementPath::Degraded,
                (Tri::No, Tri::No) => EnforcementPath::NotInstalled,
                _ => EnforcementPath::Unresolved,
            }
        };
        Ok(CompiledControl {
            authority,
            protection,
            signals,
            interlocking,
            enforcement,
            path,
        })
    }
}

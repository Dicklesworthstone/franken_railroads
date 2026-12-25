//! The only authority table and overlay evaluation (§29.4).
//!
//! A raw query is a question about a cell, never an executable permit.
//! At every intake, bind the query to a decoded operation. Only the checked
//! constructors can produce a draft or grant, and neither one sends it.
use std::collections::{BTreeMap, BTreeSet};

use crate::{
    ArtifactDigest, DeskKindId, Digest, ExposureClaimKind, FieldPath, RcCode,
    RegisteredOperationId, SchemaId, rc, source,
};
pub use crate::{Mode, Pin, PrincipalKind, Target};
mod intake;
mod manifest;
mod standing;
pub use intake::*;
pub(crate) use manifest::validate_manifest;
pub use manifest::{Act, OperationPayload, PayloadValue, RefusalReason, desk_kind};
pub use standing::*;

// The compiler emits these projections together. The registry loader remains
// usable for checks of a proposed registry before it has been installed.
include!("../generated/policy.rs");
include!("../generated/envelope.rs");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectClass {
    Ec0Info,
    Ec1InternalPlan,
    Ec2CommercialMinor,
    Ec3CommercialBinding,
    Ec4OperationalNonMovement,
    Ec6CorporateStrategic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassSlot {
    Ec(EffectClass),
    Ec4Approved,
    MovementSlotAbsent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rung {
    R0Sim,
    R1PublicReplay,
    R2Shadow,
    R3Recommend,
    R4Delegated,
    R5DelegatedTier2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseType {
    SimApply,
    Advice,
    ShadowLog,
    Draft,
    HumanApproval,
    Standing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DelegationEpoch(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelegationState {
    None,
    Live { epoch: DelegationEpoch },
    Suspended,
    Revoked,
    Expired,
}

impl DelegationState {
    fn live_epoch(self) -> Option<DelegationEpoch> {
        match self {
            Self::Live { epoch } => Some(epoch),
            #[cfg(feature = "mut-authz-suspended-as-live")]
            Self::Suspended => {
                eprintln!("MUTANT_ACTIVATED: mut-authz-suspended-as-live (last live epoch)");
                Some(DelegationEpoch(3))
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthQuery {
    pub mode: Mode,
    pub rung: Rung,
    pub slot: ClassSlot,
    pub release: ReleaseType,
    pub principal: PrincipalKind,
    pub target: Target,
    pub desk: DeskKindId,
    pub pin: Pin,
    pub delegation: DelegationState,
    pub exposure_fits: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Requirements {
    pub human_tokens: u8,
    pub strong_pin: bool,
    pub live_monitors: bool,
    pub exposure_fit: bool,
    pub standing_basis: bool,
    pub exposure_receipt: bool,
}

impl Requirements {
    const fn for_release(release: ReleaseType) -> Self {
        let standing = matches!(release, ReleaseType::Standing);
        Self {
            human_tokens: matches!(release, ReleaseType::HumanApproval) as u8,
            strong_pin: standing,
            live_monitors: standing,
            exposure_fit: standing || matches!(release, ReleaseType::HumanApproval),
            standing_basis: standing,
            exposure_receipt: standing,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Admit(Requirements),
    Refuse(RcCode),
}

impl Decision {
    pub fn requirements(self) -> Result<Requirements, RcCode> {
        match self {
            Self::Admit(req) => Ok(req),
            Self::Refuse(code) => Err(code),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationManifest {
    pub rows: BTreeMap<RegisteredOperationId, OperationRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationRow {
    pub schema: SchemaId,
    pub allowed_fields: Vec<FieldPath>,
    pub slot: ClassSlot,
    pub destination_class: String,
    pub connector_op: String,
    pub floor: Option<Digest>,
    pub roster: Vec<RcCode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ec4Subset(pub BTreeSet<RegisteredOperationId>);
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeskCeilings(pub BTreeMap<DeskKindId, Rung>);
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Od03Policy {
    pub bounded_exposure_model: ArtifactDigest,
}

type Cells = [[[[Decision; 6]; 8]; 6]; 5];

/// Public read projection. The application cannot edit a live ceiling, row
/// or digest after validation. Per-slot desk ceilings stay in the index
/// because a commercial desk has separate spot and contract ceilings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixPolicy {
    pub digest: Digest,
    pub ec4_subset: Ec4Subset,
    pub desk_ceiling: DeskCeilings,
    pub envelope_real: Rung,
    pub od03: Option<Od03Policy>,
    pub operations: OperationManifest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicyMatrix {
    policy: MatrixPolicy,
    cells: Cells,
    index: manifest::Index,
}
impl PolicyMatrix {
    /// Inspect the validated policy without allowing edits that could invalidate the index.
    pub const fn policy(&self) -> &MatrixPolicy {
        &self.policy
    }
}

pub const MODES: [Mode; 5] = [
    Mode::Sim,
    Mode::Replay,
    Mode::Shadow,
    Mode::Recommend,
    Mode::Delegated,
];
pub const RUNGS: [Rung; 6] = [
    Rung::R0Sim,
    Rung::R1PublicReplay,
    Rung::R2Shadow,
    Rung::R3Recommend,
    Rung::R4Delegated,
    Rung::R5DelegatedTier2,
];
pub const SLOTS: [ClassSlot; 8] = [
    ClassSlot::Ec(EffectClass::Ec0Info),
    ClassSlot::Ec(EffectClass::Ec1InternalPlan),
    ClassSlot::Ec(EffectClass::Ec2CommercialMinor),
    ClassSlot::Ec(EffectClass::Ec3CommercialBinding),
    ClassSlot::Ec4Approved,
    ClassSlot::Ec(EffectClass::Ec4OperationalNonMovement),
    ClassSlot::MovementSlotAbsent,
    ClassSlot::Ec(EffectClass::Ec6CorporateStrategic),
];
pub const RELEASES: [ReleaseType; 6] = [
    ReleaseType::SimApply,
    ReleaseType::Advice,
    ReleaseType::ShadowLog,
    ReleaseType::Draft,
    ReleaseType::HumanApproval,
    ReleaseType::Standing,
];

impl ClassSlot {
    pub const fn index(self) -> usize {
        use EffectClass::*;
        match self {
            Self::Ec(Ec0Info) => 0,
            Self::Ec(Ec1InternalPlan) => 1,
            Self::Ec(Ec2CommercialMinor) => 2,
            Self::Ec(Ec3CommercialBinding) => 3,
            Self::Ec4Approved => 4,
            Self::Ec(Ec4OperationalNonMovement) => 5,
            Self::MovementSlotAbsent => 6,
            Self::Ec(Ec6CorporateStrategic) => 7,
        }
    }
    pub const fn name(self) -> &'static str {
        source::SLOTS[self.index()]
    }
    fn effect(self) -> Result<EffectClass, RcCode> {
        match self {
            Self::Ec(EffectClass::Ec0Info) => Err(rc(308)),
            Self::Ec(class) => Ok(class),
            Self::Ec4Approved => Ok(EffectClass::Ec4OperationalNonMovement),
            Self::MovementSlotAbsent => Err(rc(307)),
        }
    }
}

fn coordinate(values: &[&str], text: &str) -> Result<usize, String> {
    values
        .iter()
        .position(|s| *s == text)
        .ok_or_else(|| format!("unknown matrix coordinate {text:?}"))
}

fn compile(seed: &source::MatrixSeed) -> Result<Cells, String> {
    // The seed validator checks the full Cartesian product, including
    // duplicates. Nothing is copied into the result from an absent cell.
    let mut table = [[[[None; 6]; 8]; 6]; 5];
    for row in &seed.cell {
        let m = coordinate(&source::MODES, &row.mode)?;
        let r = coordinate(&source::RUNGS, &row.rung)?;
        let s = coordinate(&source::SLOTS, &row.slot)?;
        for (i, &release) in RELEASES.iter().enumerate() {
            let key = source::RELEASES[i];
            let decision = match row.release(key).and_then(source::parse_decision) {
                Some(source::SeedDecision::Refuse(code)) => Decision::Refuse(rc(code)),
                Some(source::SeedDecision::Admit(note)) => {
                    let expected = match release {
                        ReleaseType::HumanApproval => "human principal",
                        ReleaseType::Standing if RUNGS[r] == Rung::R5DelegatedTier2 => {
                            "strong pin; tier 2"
                        }
                        ReleaseType::Standing => "strong pin",
                        ReleaseType::Advice if MODES[m] == Mode::Replay && s == 0 => {
                            "registered forecast"
                        }
                        ReleaseType::ShadowLog if s == 6 => "as advice",
                        _ => "",
                    };
                    if note != expected
                        || !valid_admission(
                            MODES[m],
                            RUNGS[r],
                            SLOTS[s],
                            release,
                            seed.od03.is_some(),
                        )
                    {
                        return Err(format!(
                            "invalid admission at {}/{}/{}/{key}: {note:?}",
                            row.mode, row.rung, row.slot
                        ));
                    }
                    Decision::Admit(Requirements::for_release(release))
                }
                None => {
                    return Err(format!(
                        "missing or unknown {key} at {}/{}/{}",
                        row.mode, row.rung, row.slot
                    ));
                }
            };
            if table[m][r][s][i].replace(decision).is_some() {
                return Err(format!(
                    "duplicate cell at {}/{}/{}/{key}",
                    row.mode, row.rung, row.slot
                ));
            }
        }
    }
    if table
        .iter()
        .flatten()
        .flatten()
        .flatten()
        .any(Option::is_none)
    {
        return Err("matrix is not total".into());
    }
    Ok(table.map(|m| m.map(|r| r.map(|s| s.map(|d| d.expect("totality checked"))))))
}

// Invariants on what the v1 language can encode. A narrower table is legal.
// Only the source may grant a cell. No default admission is supplied here.
fn valid_admission(
    mode: Mode,
    rung: Rung,
    slot: ClassSlot,
    release: ReleaseType,
    od03: bool,
) -> bool {
    use ReleaseType::*;
    let info = matches!(
        slot,
        ClassSlot::Ec(EffectClass::Ec0Info) | ClassSlot::MovementSlotAbsent
    );
    match (mode, rung) {
        (Mode::Sim, Rung::R0Sim) => match release {
            Advice => slot == SLOTS[0],
            SimApply => !info,
            _ => false,
        },
        (Mode::Replay, Rung::R1PublicReplay) => info && release == Advice,
        (Mode::Shadow, Rung::R2Shadow) => release == ShadowLog,
        (Mode::Recommend, Rung::R3Recommend)
        | (Mode::Delegated, Rung::R4Delegated | Rung::R5DelegatedTier2) => match release {
            Advice => info,
            Draft | HumanApproval => !info,
            Standing => {
                mode == Mode::Delegated
                    && (slot == SLOTS[2]
                        || slot == SLOTS[4]
                        || (od03 && rung == Rung::R5DelegatedTier2 && slot == SLOTS[3]))
            }
            _ => false,
        },
        _ => false,
    }
}

impl PolicyMatrix {
    pub fn load(text: &str) -> Result<Self, String> {
        let seed = source::parse_matrix(text).map_err(|e| e.detail)?;
        if let Some(v) = source::validate_syntax(&seed).into_iter().next() {
            return Err(format!("{}: {}", v.rule, v.detail));
        }
        let cells = compile(&seed)?;
        let (manifest, index) = manifest::bind(&seed)?;
        let policy = MatrixPolicy {
            digest: Digest::hash(text.as_bytes()),
            operations: manifest.operations,
            ec4_subset: manifest.ec4_subset,
            desk_ceiling: manifest.desk_ceiling,
            envelope_real: manifest.envelope_real,
            od03: manifest.od03,
        };
        Ok(Self {
            policy,
            cells,
            index,
        })
    }

    pub fn cell(&self, mode: Mode, rung: Rung, slot: ClassSlot, release: ReleaseType) -> Decision {
        self.cells[mode as usize][rung as usize][slot.index()][release as usize]
    }

    /// Conditional authority only. Requirements are obligations for the
    /// corresponding constructor or service, never evidence of satisfaction.
    pub fn decide(&self, q: &AuthQuery) -> Decision {
        use Decision::*;
        use ReleaseType::*;
        if q.target == Target::Real && q.rung > self.policy.envelope_real {
            #[cfg(feature = "mut-authz-envelope-real-ignored")]
            {
                static FIRST: std::sync::Once = std::sync::Once::new();
                FIRST.call_once(|| {
                    eprintln!("MUTANT_ACTIVATED: mut-authz-envelope-real-ignored (skip OD-02)")
                });
            }
            #[cfg(not(feature = "mut-authz-envelope-real-ignored"))]
            return Refuse(rc(311));
        }
        let req = match self.cell(q.mode, q.rung, q.slot, q.release) {
            Admit(req) => req,
            refusal => return refusal,
        };
        if q.mode == Mode::Sim && q.target != Target::Sandbox {
            return Refuse(rc(308));
        }
        if !self.index.allows(q.desk, q.slot, q.rung) {
            return Refuse(rc(308));
        }
        match q.release {
            Draft | Standing
                if matches!(q.principal, PrincipalKind::Human | PrincipalKind::Foil) =>
            {
                return Refuse(rc(308));
            }
            HumanApproval if q.principal != PrincipalKind::Human => return Refuse(rc(312)),
            _ => {}
        }
        if req.strong_pin && q.pin != Pin::Strong {
            return Refuse(rc(846));
        }
        if req.live_monitors && q.delegation.live_epoch().is_none() {
            return Refuse(rc(310));
        }
        if req.exposure_fit && !q.exposure_fits {
            return Refuse(rc(309));
        }
        Admit(req)
    }

    pub const fn cell_count(&self) -> usize {
        source::CELLS
    }
}

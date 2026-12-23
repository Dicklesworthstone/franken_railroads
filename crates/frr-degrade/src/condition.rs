//! Public §18.4 condition vocabulary. A law operates on one installed
//! component at a time. No planner or observer can edit a passage ledger.
use super::*;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ConditionCellId(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LatentThreshold {
    pub mechanism: MechanismId,
    pub installation: InstallationId,
    pub recurrence: u32,
    pub draw: DrawKey,
    pub threshold: i128,
    pub accrued: i128,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionState {
    pub cells: Vec<(InstallationId, ConditionCellId)>,
    pub thresholds: Vec<LatentThreshold>,
    pub as_of: EventKey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Crossing {
        recurrence: u32,
        draw: DrawKey,
    },
    /// Relative to the new running surface, in whole micrometres.
    Surface {
        growth_um: u32,
        removed_um: u32,
    },
    Work {
        work: CompletedWorkId,
        effect: InterventionEffectRef,
    },
}

/// A realized, cause-linked event. These are truth events. A later inspection
/// may observe a condition without observing the events behind it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FindingRef {
    pub installation: InstallationId,
    pub mechanism: MechanismId,
    pub at: Tick,
    pub cause: Outcome,
    pub card: ContentHash,
    pub evidence: ClaimRef,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionStep {
    pub next: ConditionState,
    pub findings: Vec<FindingRef>,
    /// Increment of cumulative damage on the card's declared basis.
    pub hazards: Vec<(MechanismId, i128)>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExposureSlice {
    pub installation: InstallationId,
    pub from: EventKey,
    pub to: EventKey,
    pub axes: Vec<(QuantityId, i128)>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DrawKeys {
    pub keys: Vec<DrawKey>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RiskRates {
    pub per_mechanism: Vec<(MechanismId, i128)>,
    pub unit: ReportUnit,
}

/// §35.1 defines the record in the maintenance desk. Accept only a
/// completed work identity. A work attempt has no effect on this state.
pub trait InterventionView {
    fn work(&self) -> CompletedWorkId;
    fn asset(&self) -> AssetId;
    fn installation(&self) -> Option<InstallationId>;
    fn category(&self) -> MowCategory;
    fn effect(&self) -> InterventionEffectRef;
    fn at(&self) -> EventKey;
}

pub trait DegradationLaw {
    fn advance<W: InterventionView>(
        &self,
        prior: &ConditionState,
        exposure: &ExposureSlice,
        work: &[W],
        draws: &DrawKeys,
    ) -> Result<ConditionStep, CardRefusal>;
    fn kernel(
        &self,
        grid: &ConditionGrid,
        scenario: &DriverScenario,
        action: &ActionSpec,
    ) -> Result<TransitionKernel, CardRefusal>;
    fn risk(
        &self,
        state: &ConditionState,
        exposure: &ExposureSlice,
    ) -> Result<RiskRates, CardRefusal>;
}

fn address(out: &mut Vec<u8>, draw: DrawKey) {
    out.extend(draw.world.to_be_bytes());
    out.extend(draw.stream.get().to_be_bytes());
    out.extend(draw.entity.to_bytes());
    out.extend(draw.ordinal.to_be_bytes());
}

impl ConditionState {
    /// Portable checkpoint payload. The caller pins the card version and
    /// digest separately. Fields are fixed width, big endian, in state order.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = b"frr.condition.v1\0".to_vec();
        out.extend(self.as_of.to_bytes());
        out.extend((self.cells.len() as u64).to_be_bytes());
        for (installation, cell) in &self.cells {
            out.extend(installation.to_bytes());
            out.extend(cell.0.to_be_bytes());
        }
        out.extend((self.thresholds.len() as u64).to_be_bytes());
        for clock in &self.thresholds {
            out.extend(clock.mechanism.to_bytes());
            out.extend(clock.installation.to_bytes());
            out.extend(clock.recurrence.to_be_bytes());
            address(&mut out, clock.draw);
            out.extend(clock.threshold.to_be_bytes());
            out.extend(clock.accrued.to_be_bytes());
        }
        out
    }
}

impl ConditionStep {
    pub fn digest(&self) -> ContentHash {
        let mut out = b"frr.condition.step.v1\0".to_vec();
        out.extend(self.next.canonical_bytes());
        out.extend((self.findings.len() as u64).to_be_bytes());
        for event in &self.findings {
            out.extend(event.installation.to_bytes());
            out.extend(event.mechanism.to_bytes());
            out.extend(event.at.to_bytes());
            out.extend(event.card.to_bytes());
            out.extend(event.evidence.to_bytes());
            match event.cause {
                Outcome::Crossing { recurrence, draw } => {
                    out.push(0);
                    out.extend(recurrence.to_be_bytes());
                    address(&mut out, draw);
                }
                Outcome::Surface {
                    growth_um,
                    removed_um,
                } => {
                    out.push(1);
                    out.extend(growth_um.to_be_bytes());
                    out.extend(removed_um.to_be_bytes());
                }
                Outcome::Work { work, effect } => {
                    out.push(2);
                    out.extend(work.to_bytes());
                    out.extend(effect.0.to_bytes());
                }
            }
        }
        out.extend((self.hazards.len() as u64).to_be_bytes());
        for (mechanism, increment) in &self.hazards {
            out.extend(mechanism.to_bytes());
            out.extend(increment.to_be_bytes());
        }
        ContentHash::hash(&out)
    }
}

//! Exact, single-epoch planning kernel. Every row starts at a renewal
//! origin with zero accrued dose. Chaining these rows across an unfinished
//! latent lifetime is unsupported. For an aged clock use DegradationLaw::risk.
use super::*;
use std::collections::BTreeMap;

pub(crate) const WORDS: u64 = 1_u64 << 32;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConditionGridRef(pub ContentHash);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionSpecRef(pub ContentHash);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DriverScenarioRef(pub ContentHash);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObservationModelRef(pub ContentHash);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionGrid {
    pub cells: Vec<ConditionCellId>,
    pub axes: Vec<DriverAxis>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DriverScenario {
    pub axes: Vec<(DriverAxis, i128)>,
    pub epoch_ms: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionSpec {
    pub kind: MowCategory,
    pub scope: WorkScopeRef,
    /// Explicit post-action cell for a repair. Inspections, fixed-depth
    /// grinds and residual tamping retain their state-dependent rule.
    pub reset: Option<ConditionCellId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KernelCell {
    pub next: ConditionCellId,
    pub weight: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KernelRow {
    pub from: ConditionCellId,
    pub transitions: Vec<KernelCell>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransitionKernel {
    pub card: ContentHash,
    pub grid: ConditionGridRef,
    pub action: ActionSpecRef,
    pub driver_scenario: DriverScenarioRef,
    pub elapsed_ms: i64,
    pub weight_scale: u64,
    pub rows: Vec<KernelRow>,
    pub observation: ObservationModelRef,
    pub evidence: ClaimRef,
}

impl ConditionGrid {
    pub fn reference(&self) -> ConditionGridRef {
        let mut out = b"frr.condition.grid.v1\0".to_vec();
        out.extend((self.cells.len() as u64).to_be_bytes());
        for cell in &self.cells {
            out.extend(cell.0.to_be_bytes());
        }
        for &driver in &self.axes {
            axis_bytes(&mut out, driver);
        }
        ConditionGridRef(ContentHash::hash(&out))
    }
}

impl ActionSpec {
    pub fn reference(&self) -> ActionSpecRef {
        let mut out = b"frr.condition.action.v1\0".to_vec();
        out.push(self.kind as u8);
        out.extend(self.scope.to_bytes());
        if let Some(cell) = self.reset {
            out.extend(cell.0.to_be_bytes());
        }
        ActionSpecRef(ContentHash::hash(&out))
    }
}

impl DriverScenario {
    pub fn reference(&self) -> DriverScenarioRef {
        let mut out = b"frr.condition.epoch.v1\0".to_vec();
        out.extend(self.epoch_ms.to_be_bytes());
        for &(driver, value) in &self.axes {
            axis_bytes(&mut out, driver);
            out.extend(value.to_be_bytes());
        }
        DriverScenarioRef(ContentHash::hash(&out))
    }
}

/// HYPOTHESIS. A binary condition indication with a false-positive rate
/// and an explicit detection curve, in thousandths. No message conveys no
/// information. Only a delivered indication can change the prediction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObservationModel {
    family: Family,
    detection: [u16; 4],
}

pub fn observation_model(family: Family) -> ObservationModel {
    let detection = match family {
        Family::RailIntegrity => [10, 250, 750, 980],
        Family::WearAndRcf => [20, 350, 650, 950],
        _ => [30, 300, 700, 940],
    };
    ObservationModel { family, detection }
}

impl ObservationModel {
    pub fn reference(self) -> ObservationModelRef {
        let mut out = b"frr.condition.observation.v1\0".to_vec();
        out.extend((self.family as u16).to_be_bytes());
        for n in self.detection {
            out.extend(n.to_be_bytes());
        }
        ObservationModelRef(ContentHash::hash(&out))
    }

    pub fn detection_per_thousand(self, cell: ConditionCellId) -> u16 {
        let band = if self.family == Family::WearAndRcf {
            cell.0.div_ceil(100)
        } else {
            cell.0
        };
        self.detection[band.min(3) as usize]
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionBelief {
    pub weights: Vec<KernelCell>,
    pub denominator: u64,
}

impl TransitionKernel {
    /// Check the full grid and order, including the rows no policy chose.
    /// A deficit, duplicate destination or overflowing sum is a refusal.
    pub fn validate(&self, grid: &ConditionGrid) -> Result<(), CardRefusal> {
        if self.grid != grid.reference()
            || self.rows.is_empty()
            || self.rows.len() != grid.cells.len()
            || !grid.cells.windows(2).all(|pair| pair[0] < pair[1])
        {
            return Err(outside(CONDITION));
        }
        if self.elapsed_ms <= 0 {
            return Err(outside(TIME));
        }
        if self.weight_scale == 0 {
            return Err(outside(WEIGHTS));
        }
        for (row, &cell) in self.rows.iter().zip(&grid.cells) {
            if row.from != cell {
                return Err(outside(CONDITION));
            }
            let mut last = None;
            let mut sum = 0_u64;
            for dest in &row.transitions {
                if dest.weight == 0
                    || last.is_some_and(|prev| prev >= dest.next)
                    || grid.cells.binary_search(&dest.next).is_err()
                {
                    return Err(outside(WEIGHTS));
                }
                last = Some(dest.next);
                sum = sum
                    .checked_add(dest.weight)
                    .ok_or_else(|| outside(WEIGHTS))?;
            }
            if sum != self.weight_scale {
                return Err(outside(WEIGHTS));
            }
        }
        Ok(())
    }

    /// Predict from a known origin, then condition on the delivered signal
    /// with exact integer likelihoods. The posterior keeps its own denominator.
    pub fn belief(
        &self,
        grid: &ConditionGrid,
        start: ConditionCellId,
        model: ObservationModel,
        delivered: Option<bool>,
    ) -> Result<ConditionBelief, CardRefusal> {
        self.validate(grid)?;
        if self.observation != model.reference() {
            return Err(CardRefusal::Unadmitted(model.reference().0));
        }
        let index = grid
            .cells
            .binary_search(&start)
            .map_err(|_| outside(CONDITION))?;
        let mut weights = self.rows[index].transitions.clone();
        let mut denominator = 0_u64;
        for cell in &mut weights {
            let p = u64::from(model.detection_per_thousand(cell.next));
            let factor = match delivered {
                None => 1,
                Some(true) => p,
                Some(false) => 1000 - p,
            };
            cell.weight = cell
                .weight
                .checked_mul(factor)
                .ok_or_else(|| outside(WEIGHTS))?;
            denominator = denominator
                .checked_add(cell.weight)
                .ok_or_else(|| outside(WEIGHTS))?;
        }
        if denominator == 0 {
            return Err(outside(WEIGHTS));
        }
        Ok(ConditionBelief {
            weights,
            denominator,
        })
    }
}

impl LoadedLaw<'_> {
    /// Count the u32 words whose quantized threshold is at most the dose.
    /// This integrates the same floor interpolation as the simulation.
    pub(crate) fn words_through(&self, dose: i128) -> Result<u64, CardRefusal> {
        let mut lo = 0;
        let mut hi = WORDS;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let life = self
                .prior
                .quantiles()
                .sample(mid as u32)
                .map_err(|_| outside(DAMAGE))?;
            if i128::from(life) <= dose {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        Ok(lo)
    }

    pub(crate) fn compile_kernel(
        &self,
        grid: &ConditionGrid,
        scenario: &DriverScenario,
        action: &ActionSpec,
    ) -> Result<TransitionKernel, CardRefusal> {
        if scenario.epoch_ms <= 0 {
            return Err(outside(TIME));
        }
        if grid.axes != self.card().drivers {
            return Err(CardRefusal::UnitMismatch);
        }
        if action.scope != self.query.scope {
            return Err(outside(OBJECT));
        }
        let axes = self.prior.checked_axes(&scenario.axes)?;
        let increment = self.increment(&axes, scenario.epoch_ms)?;
        let effect = self.effect(action.kind)?;
        let target = (effect == Effect::Repair).then_some(ConditionCellId(0));
        if action.reset != target {
            return Err(outside(HISTORY));
        }
        // From zero, a supported exposure (< 2*minimum) crosses at most once.
        let crossing = self.words_through(increment)?;
        let mut rows = Vec::with_capacity(grid.cells.len());
        for &from in &grid.cells {
            self.validate_cell(from)?;
            let mut weights = BTreeMap::new();
            for (active, weight) in [
                (from, WORDS - crossing),
                (self.after_crossing(from), crossing),
            ] {
                if weight == 0 {
                    continue;
                }
                let (surface, _) = self.surface(active, &axes)?;
                *weights.entry(effect.apply(surface)).or_insert(0_u64) += weight;
            }
            let transitions = weights
                .into_iter()
                .map(|(next, weight)| KernelCell { next, weight })
                .collect();
            rows.push(KernelRow { from, transitions });
        }
        let kernel = TransitionKernel {
            card: self.card().version,
            grid: grid.reference(),
            action: action.reference(),
            driver_scenario: scenario.reference(),
            elapsed_ms: scenario.epoch_ms,
            weight_scale: WORDS,
            rows,
            observation: observation_model(self.family()).reference(),
            evidence: self.card().evidence,
        };
        kernel.validate(grid)?;
        Ok(kernel)
    }
}

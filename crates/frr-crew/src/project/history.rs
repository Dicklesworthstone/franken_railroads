//! Opening balances are bound to one prefix. A missing bound does not
//! acquire a value by virtue of seeing the first interval after the cut.
use super::ProjectionError;
use crate::hos::{
    ClauseId, CrewPlanRef, DutyHistory, EmployeeRef, HosRegime, RailroadId, RegimeScope,
    ScenarioVariantRef, Tick,
};
use frr_core::Digest;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Balance {
    Unsupported,
    Known(i128),
}

impl Balance {
    pub(super) fn charge(self, amount: i128) -> Self {
        match self {
            Self::Known(n) => Self::Known(n + amount),
            Self::Unsupported => Self::Unsupported,
        }
    }

    pub fn within(self, limit: Tick) -> Option<bool> {
        match self {
            Self::Known(n) => Some(n <= i128::from(limit.get())),
            Self::Unsupported => None,
        }
    }
}

/// The supplied contents of DutyHistory::DeclaredSynthetic.state. The
/// same scenario with a different person, cut or balance has a different
/// reference. Bounds must be in ascending clause order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredStart {
    pub employee: EmployeeRef,
    pub carrier: RailroadId,
    pub through: Tick,
    pub bounds: Vec<(ClauseId, Tick)>,
}

impl DeclaredStart {
    pub fn reference(&self, scenario: ScenarioVariantRef) -> Result<CrewPlanRef, ProjectionError> {
        if self.bounds.windows(2).any(|w| w[0].0 >= w[1].0)
            || self.bounds.iter().any(|(_, t)| *t < Tick::ZERO)
        {
            return Err(ProjectionError::History);
        }
        let bytes = serde_json::to_vec(&(
            "frr.crew.start/v1",
            scenario,
            self.employee,
            self.carrier,
            self.through,
            &self.bounds,
        ))
        .map_err(|_| ProjectionError::History)?;
        Ok(CrewPlanRef(Digest::hash(&bytes)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    pub synthetic: bool,
    pub carrier: RailroadId,
    pub through: Tick,
    balances: BTreeMap<ClauseId, Balance>,
    pub(super) others: BTreeMap<RailroadId, BTreeMap<ClauseId, Balance>>,
}

impl Opening {
    pub(super) fn unseeded(carrier: RailroadId, through: Tick, regime: &HosRegime) -> Self {
        Self {
            synthetic: matches!(regime.scope, RegimeScope::Synthetic { .. }),
            carrier,
            through,
            balances: BTreeMap::new(),
            others: BTreeMap::new(),
        }
    }

    pub fn get(&self, clause: ClauseId) -> Balance {
        self.balances
            .get(&clause)
            .copied()
            .unwrap_or(Balance::Unsupported)
    }

    pub(super) fn add_carrier(&mut self, other: Self) -> Result<(), ProjectionError> {
        if other.carrier == self.carrier
            || self.others.insert(other.carrier, other.balances).is_some()
        {
            return Err(ProjectionError::History);
        }
        self.synthetic |= other.synthetic;
        Ok(())
    }

    pub(super) fn resolve(
        employee: EmployeeRef,
        carrier: RailroadId,
        at: Tick,
        regime: &HosRegime,
        history: &DutyHistory,
        declared: Option<&DeclaredStart>,
    ) -> Result<Self, ProjectionError> {
        let mut synthetic = matches!(regime.scope, RegimeScope::Synthetic { .. });
        let bounds = match history {
            DutyHistory::Evidenced {
                through, bounds, ..
            } if *through == at => bounds.as_slice(),
            DutyHistory::DeclaredSynthetic { state, scenario } => {
                let value = declared.ok_or(ProjectionError::History)?;
                if value.employee != employee
                    || value.carrier != carrier
                    || value.through != at
                    || matches!(regime.scope, RegimeScope::Synthetic { variant, .. } if variant != *scenario)
                    || value.reference(*scenario)? != *state
                {
                    return Err(ProjectionError::History);
                }
                synthetic = true;
                value.bounds.as_slice()
            }
            DutyHistory::Missing { clauses, since }
                if !clauses.is_empty() && since.is_none_or(|t| t <= at) =>
            {
                &[]
            }
            _ => return Err(ProjectionError::History),
        };
        let mut balances = BTreeMap::new();
        for &(id, bound) in bounds {
            if bound < Tick::ZERO
                || balances
                    .insert(id, Balance::Known(i128::from(bound.get())))
                    .is_some()
            {
                return Err(ProjectionError::History);
            }
        }
        Ok(Self {
            synthetic,
            carrier,
            through: at,
            balances,
            others: BTreeMap::new(),
        })
    }
}

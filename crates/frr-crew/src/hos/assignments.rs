//! Plan inputs. Missing coverage is a separate case from a declared
//! synthetic start, including on the wire.
use super::{
    ActivityRecord, AssignmentRef, ClauseId, CrewDistrictId, CrewPlanRef, EmployeeRef,
    Jurisdiction, ScenarioVariantRef, ServiceRun, Tick, wire,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CraftSet(pub u8);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CrewRoleSet(pub u8);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ActivitySet(pub u16);

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssignmentScope {
    #[serde(with = "wire::assignment")]
    pub assignment: AssignmentRef,
    pub jurisdictions: Vec<Jurisdiction>,
    pub interval: (Tick, Tick),
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlannedCrewAssignment {
    #[serde(with = "wire::assignment")]
    pub assignment: AssignmentRef,
    pub district: CrewDistrictId,
    pub crafts: CraftSet,
    #[serde(with = "wire::run")]
    pub service: ServiceRun,
    pub planned: Vec<ActivityRecord>,
    pub history: Vec<(EmployeeRef, DutyHistory)>,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DutyHistory {
    Evidenced {
        prefix: CrewPlanRef,
        through: Tick,
        #[serde(with = "bounds")]
        bounds: Vec<(ClauseId, Tick)>,
    },
    DeclaredSynthetic {
        state: CrewPlanRef,
        scenario: ScenarioVariantRef,
    },
    Missing {
        #[serde(with = "missing")]
        clauses: Vec<ClauseId>,
        since: Option<Tick>,
    },
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum HistoryError {
    NoMissingClauses,
    NegativeBound(ClauseId),
}

impl std::fmt::Display for HistoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoMissingClauses => f.write_str("missing duty history must name a clause"),
            Self::NegativeBound(id) => write!(f, "negative accumulated time for clause {}", id.0),
        }
    }
}

impl std::error::Error for HistoryError {}

impl DutyHistory {
    pub fn missing(clauses: Vec<ClauseId>, since: Option<Tick>) -> Result<Self, HistoryError> {
        missing::check(&clauses)?;
        Ok(Self::Missing { clauses, since })
    }

    pub fn evidenced(
        prefix: CrewPlanRef,
        through: Tick,
        bounds: Vec<(ClauseId, Tick)>,
    ) -> Result<Self, HistoryError> {
        bounds::check(&bounds)?;
        Ok(Self::Evidenced {
            prefix,
            through,
            bounds,
        })
    }
}

// Public enum literals must pass the same checks on both sides of the wire.
mod missing {
    use super::*;
    pub(super) fn check(clauses: &[ClauseId]) -> Result<(), HistoryError> {
        if clauses.is_empty() {
            Err(HistoryError::NoMissingClauses)
        } else {
            Ok(())
        }
    }
    pub(super) fn serialize<S: Serializer>(v: &[ClauseId], s: S) -> Result<S::Ok, S::Error> {
        check(v).map_err(serde::ser::Error::custom)?;
        v.serialize(s)
    }
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<ClauseId>, D::Error> {
        let v = Vec::deserialize(d)?;
        check(&v).map_err(serde::de::Error::custom)?;
        Ok(v)
    }
}

mod bounds {
    use super::*;
    pub(super) fn check(bounds: &[(ClauseId, Tick)]) -> Result<(), HistoryError> {
        for &(id, tick) in bounds {
            if tick < Tick::ZERO {
                return Err(HistoryError::NegativeBound(id));
            }
        }
        Ok(())
    }
    pub(super) fn serialize<S: Serializer>(
        v: &[(ClauseId, Tick)],
        s: S,
    ) -> Result<S::Ok, S::Error> {
        check(v).map_err(serde::ser::Error::custom)?;
        v.serialize(s)
    }
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<Vec<(ClauseId, Tick)>, D::Error> {
        let v = Vec::deserialize(d)?;
        check(&v).map_err(serde::de::Error::custom)?;
        Ok(v)
    }
}

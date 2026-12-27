//! The owning §16.6 table drives the checker. Stable identifiers survive
//! wording changes but any change to the document invalidates prior checks.
use crate::schema::{ConstraintId, UnitTag};
use frr_core::{Digest, quantity::MeasureUnitId};
use serde::Deserialize;
use std::{collections::BTreeSet, sync::OnceLock};

pub const CONSTRAINTS: &str = include_str!("../../../../registries/plan_constraints.toml");

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Family {
    Rights,
    TrainLength,
    TonnageAndPower,
    Blocking,
    Connections,
    Crew,
    Locomotives,
    Cars,
    HazmatPlacement,
    Interchange,
    Customer,
    Conservation,
    DatedResourceOccupancy,
}

impl Family {
    pub const ALL: [Self; 13] = [
        Self::Rights,
        Self::TrainLength,
        Self::TonnageAndPower,
        Self::Blocking,
        Self::Connections,
        Self::Crew,
        Self::Locomotives,
        Self::Cars,
        Self::HazmatPlacement,
        Self::Interchange,
        Self::Customer,
        Self::Conservation,
        Self::DatedResourceOccupancy,
    ];

    fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Rights => ("rights", "Rights"),
            Self::TrainLength => ("train-length", "Train length"),
            Self::TonnageAndPower => ("tonnage-and-power", "Tonnage and power"),
            Self::Blocking => ("blocking", "Blocking"),
            Self::Connections => ("connections", "Connections"),
            Self::Crew => ("crew", "Crew"),
            Self::Locomotives => ("locomotives", "Locomotives"),
            Self::Cars => ("cars", "Cars"),
            Self::HazmatPlacement => ("hazmat-placement", "Hazmat placement"),
            Self::Interchange => ("interchange", "Interchange"),
            Self::Customer => ("customer", "Customer"),
            Self::Conservation => ("conservation", "Conservation"),
            Self::DatedResourceOccupancy => {
                ("dated-resource-occupancy", "Dated resource occupancy")
            }
        }
    }

    pub fn constraint(self) -> ConstraintId {
        let id = self.names().0;
        ConstraintId::new(Digest::hash(
            format!("frr.plan.constraint/v1\0{id}").as_bytes(),
        ))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    schema_version: u16,
    units: Units,
    constraint: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    family: String,
    check: String,
    data_owner: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Units {
    count: u16,
    mm: u16,
    ms: u16,
    kg: u16,
}

#[derive(Clone, Copy)]
pub(super) enum Unit {
    Count,
    Mm,
    Ms,
    Kg,
}

pub(super) struct Registry {
    pub families: Vec<Family>,
    units: Units,
}

impl Registry {
    pub fn unit(&self, unit: Unit) -> UnitTag {
        let id = match unit {
            Unit::Count => self.units.count,
            Unit::Mm => self.units.mm,
            Unit::Ms => self.units.ms,
            Unit::Kg => self.units.kg,
        };
        UnitTag::new(MeasureUnitId::from_registered(id))
    }
}

pub(super) fn parse(text: &str, implemented: &[Family]) -> Result<Registry, String> {
    let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
    let u = &file.units;
    if file.schema_version != 1 || [u.count, u.mm, u.ms, u.kg] != [5632, 5633, 5634, 5635] {
        return Err("invalid constraint registry version or plan units".into());
    }
    let mut remaining: BTreeSet<_> = implemented.iter().copied().collect();
    if remaining.len() != implemented.len() {
        return Err("duplicate checker registration".into());
    }
    let mut families = Vec::new();
    for row in file.constraint {
        let Some(family) = implemented
            .iter()
            .copied()
            .find(|f| f.names() == (row.id.as_str(), row.family.as_str()))
        else {
            return Err(format!(
                "unrecognized constraint {} ({})",
                row.id, row.family
            ));
        };
        if !remaining.remove(&family)
            || row.check.trim().is_empty()
            || row.data_owner.trim().is_empty()
        {
            return Err(format!("duplicate or incomplete constraint {}", row.id));
        }
        families.push(family);
    }
    if !remaining.is_empty() {
        return Err(format!("missing constraints for {remaining:?}"));
    }
    Ok(Registry {
        families,
        units: file.units,
    })
}

/// Used by registry-check on the selected checkout, even when the executable
/// itself was built from a different checkout.
pub fn validate_constraints(text: &str) -> Result<usize, String> {
    Ok(parse(text, &Family::ALL)?.families.len())
}

pub(super) fn installed() -> Result<&'static Registry, &'static str> {
    static INSTALLED: OnceLock<Result<Registry, String>> = OnceLock::new();
    INSTALLED
        .get_or_init(|| parse(CONSTRAINTS, &Family::ALL))
        .as_ref()
        .map_err(String::as_str)
}

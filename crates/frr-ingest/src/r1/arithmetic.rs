//! Reproduce filed identities before comparing the filing with a network.
//! No expectation in this module comes from the BNSF known answers.
use super::{Cell, FiledLine, Miles, OperatingClass as Class, Schedule, Scope, at};
use crate::{CanonicalTable, ParseRefusal, refusal};
use std::collections::{BTreeMap, BTreeSet};

/// Whole-mile rounding per filed identity. The instructions count a half
/// mile and over as a mile. Keep the sum in thousandths until that boundary.
pub fn sum_whole_miles(terms: impl IntoIterator<Item = Miles>) -> Result<u64, ParseRefusal> {
    let mut total = 0u128;
    let overflow = || refusal(None, "R-1: mileage total overflow");
    for length in terms {
        let mut value = u128::from(length.thousandths());
        if cfg!(feature = "mut-r1-round-each-row") && !value.is_multiple_of(1000) {
            eprintln!("MUTANT_ACTIVATED: mut-r1-round-each-row (premature whole-mile rounding)");
            value = ((value + 500) / 1000) * 1000;
        }
        total = total.checked_add(value).ok_or_else(overflow)?;
    }
    u64::try_from(total.checked_add(500).ok_or_else(overflow)? / 1000).map_err(|_| overflow())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    pub schedule: u16,
    pub scope: Scope,
    pub line: u16,
    pub column: char,
    pub filed: Cell,
    pub calculated_miles: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Arithmetic {
    pub checked: usize,
    pub differences: Vec<Difference>,
}

impl Arithmetic {
    pub fn agrees(&self) -> bool {
        self.checked != 0 && self.differences.is_empty()
    }

    fn compare(
        &mut self,
        address: (u16, Scope, u16, char),
        filed: Cell,
        terms: impl Iterator<Item = Cell>,
    ) -> Result<(), ParseRefusal> {
        let mut present = terms.flatten().peekable();
        if filed.is_none() && present.peek().is_none() {
            return Ok(());
        }
        let calculated_miles = sum_whole_miles(present)?;
        self.checked += 1;
        // Some printed cells (including all-zero rows) are left blank.
        // Do not impute a reported zero in the canonical row.
        if !match filed {
            None => calculated_miles == 0,
            Some(v) => v.as_whole() == Some(calculated_miles),
        } {
            let (schedule, scope, line, column) = address;
            self.differences.push(Difference {
                schedule,
                scope,
                line,
                column,
                filed,
                calculated_miles,
            });
        }
        Ok(())
    }
}

/// Refuse a mixed, incomplete or stale table, distinguish a complete
/// filing with arithmetic discrepancies from a malformed input.
pub fn check(table: &CanonicalTable<FiledLine>) -> Result<Arithmetic, ParseRefusal> {
    let missing = || refusal(None, "R-1: incomplete or mixed filing");
    let filing = &table.rows.first().ok_or_else(missing)?.filing;
    if !table.verify() {
        return Err(refusal(None, "R-1: table digest mismatch"));
    }
    let mut result = Arithmetic::default();
    let mut track = BTreeMap::new();
    let mut road = BTreeMap::new();
    let mut territories = BTreeSet::new();
    let mut provinces = Vec::new();
    for record in &table.rows {
        if &record.filing != filing {
            return Err(missing());
        }
        let n = record.line;
        match &record.schedule {
            Schedule::S700(v) => {
                if v.share()?.is_some() != matches!(v.class, Class::Owned | Class::Joint) {
                    return Err(at(n, "R-1: unexpected or missing 700(b)"));
                }
                if track.insert((v.scope, n), v).is_some() {
                    return Err(at(n, "R-1: duplicate 700 line"));
                }
                result.compare(
                    (700, v.scope, n, 'i'),
                    v.c_to_i[6],
                    v.c_to_i[..6].iter().copied(),
                )?;
            }
            Schedule::S702(v) => {
                let region = v.region()?;
                if road.insert(n, v).is_some()
                    || !territories.insert(region)
                    || (n == 32) != region.is_none()
                {
                    return Err(at(n, "R-1: duplicate or displaced 702 entry"));
                }
                if region.is_some_and(|code| code.starts_with("CA-")) {
                    provinces.push(v.b_to_i[5]);
                }
                // Column (h) is never part of the operated mileage.
                result.compare(
                    (702, Scope::System, n, 'g'),
                    v.b_to_i[5],
                    v.b_to_i[..5].iter().copied(),
                )?;
            }
        }
    }
    let states = (1..=31)
        .map(|n| road.get(&n).copied().ok_or_else(missing))
        .collect::<Result<Vec<_>, _>>()?;
    let sum = road.get(&32).ok_or_else(missing)?;
    if road.len() != 32 || track.len() != 21 {
        return Err(missing());
    }
    if sum.b_to_i[5].is_none() {
        return Err(at(32, "R-1: missing 702(g) operated total"));
    }
    for (col, letter) in ('b'..='i').enumerate() {
        result.compare(
            (702, Scope::System, 32, letter),
            sum.b_to_i[col],
            states.iter().map(|r| r.b_to_i[col]),
        )?;
    }
    for scope in [Scope::System, Scope::IncludedCanada] {
        let get = |n, class| {
            track
                .get(&(scope, n))
                .copied()
                .filter(|v| v.class == class)
                .ok_or_else(missing)
        };
        let system = scope == Scope::System;
        let owned = get(1, Class::Owned)?;
        let joints = (2..=if system { 8 } else { 2 })
            .map(|n| get(n, Class::Joint))
            .collect::<Result<Vec<_>, _>>()?;
        let subtotal = get(if system { 11 } else { 3 }, Class::OwnedSubtotal)?;
        let mut classes = vec![
            subtotal,
            get(if system { 13 } else { 4 }, Class::Proprietary)?,
        ];
        if system {
            classes.extend([get(14, Class::Lease)?, get(15, Class::ContingentRent)?]);
        }
        classes.push(get(if system { 16 } else { 5 }, Class::Trackage)?);
        let grand = get(57, Class::GrandTotal)?;
        // These identities require reported values. An absent cached
        // formula is not evidence of a filed total of zero.
        if grand.c_to_i[0].is_none() || grand.c_to_i[6].is_none() {
            return Err(at(57, "R-1: missing 700 road or track total"));
        }
        if subtotal.c_to_i[0].is_none() {
            return Err(at(
                if system { 11 } else { 3 },
                "R-1: missing 700(c) ownership subtotal",
            ));
        }
        for (col, letter) in ('c'..='i').enumerate() {
            if system {
                let joint = get(9, Class::JointSubtotal)?;
                result.compare(
                    (700, scope, 9, letter),
                    joint.c_to_i[col],
                    joints.iter().map(|r| r.c_to_i[col]),
                )?;
            }
            // Joint road on 700 is measured in full, independently of (b).
            // Recalculate from the individual lines, even if the printed
            // joint subtotal itself was wrong.
            result.compare(
                (700, scope, if system { 11 } else { 3 }, letter),
                subtotal.c_to_i[col],
                std::iter::once(owned.c_to_i[col]).chain(joints.iter().map(|r| r.c_to_i[col])),
            )?;
            result.compare(
                (700, scope, 57, letter),
                grand.c_to_i[col],
                classes.iter().map(|r| r.c_to_i[col]),
            )?;
        }
        if system {
            // Allocation among classes can differ on 702. Only compare
            // total operated road across the two system identities.
            result.compare(
                (702, scope, 32, 'g'),
                sum.b_to_i[5],
                std::iter::once(grand.c_to_i[0]),
            )?;
        } else {
            // Check the included Canadian memorandum independently. A
            // reallocation across the border can preserve system totals.
            result.compare(
                (700, scope, 57, 'c'),
                grand.c_to_i[0],
                provinces.iter().copied(),
            )?;
        }
    }
    Ok(result)
}

//! Cross-schedule checks under §14.4. A residual has a direction and
//! reference operand. It is never itself evidence of a common population.
use super::{
    operating::{Amount, Reported},
    schedule720, schedule755,
};
use crate::{CanonicalTable, ParseRefusal, SnapshotId, refusal};
use frr_core::{
    ContentHash,
    quantity::{Rational, Rounding},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

pub const REGISTRY: &str = include_str!("../../../../registries/r1_operands.toml");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Registry,
    Operand,
    Witness,
    Arithmetic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, PartialOrd, Ord)]
pub enum Operand {
    #[serde(rename = "720AD")]
    Freight,
    #[serde(rename = "755L104")]
    Filed,
    /// Measured only as the negative control. No corresponding entry
    /// exists in the production registry.
    #[serde(rename = "720TOTAL")]
    Displayed,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    schedule: u16,
    lines: Vec<u16>,
    columns: String,
    unit: String,
    scale: u32,
    rounding: String,
}

/// A parsed table still needs validation. Grammar alone cannot prevent
/// accidentally binding the filed total to a component or shifting units.
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct Registry(BTreeMap<Operand, Definition>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair([Operand; 2]);

impl Registry {
    pub fn pair(&self, left: &str, right: &str) -> Result<Pair, Error> {
        use Operand::*;
        if !self.0.contains_key(&Freight) || !self.0.contains_key(&Filed) {
            return Err(Error::Registry);
        }
        for (id, d) in &self.0 {
            let (schedule, lines, columns, scale): (_, &[u16], _, _) = match id {
                Freight => (720, &[1, 2, 3, 4], "b*c", 100),
                Filed => (755, &[104], "b/1000", 1000),
                Displayed => (720, &[6], "b*c", 100),
            };
            if d.schedule != schedule
                || d.lines != lines
                || d.columns != columns
                || d.scale != scale
                || d.rounding != "half_even"
                || d.unit != "million_gtm"
            {
                return Err(Error::Registry);
            }
        }
        let resolve = |name| {
            let id = match name {
                "720AD" => Freight,
                "755L104" => Filed,
                "720TOTAL" => Displayed,
                _ => return Err(Error::Operand),
            };
            self.0.contains_key(&id).then_some(id).ok_or(Error::Operand)
        };
        let pair = [resolve(left)?, resolve(right)?];
        if pair[0] == pair[1] || !pair.contains(&Filed) {
            return Err(Error::Operand);
        }
        Ok(Pair(pair))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Value {
    pub operand: Operand,
    pub snapshot: SnapshotId,
    pub table: ContentHash,
    pub million_gtm: Reported,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Products {
    track: Value,
    train: Value,
    displayed: Value,
}

impl Products {
    /// Both interpreters validate every address, stamp and column before
    /// any arithmetic. The source, year and respondent identify the filing.
    /// Its track and train populations may still differ.
    pub fn read(
        track: &CanonicalTable<schedule720::Cell>,
        train: &CanonicalTable<schedule755::Cell>,
    ) -> Result<Self, ParseRefusal> {
        let freight = schedule720::ad_products(track)?;
        let filed = schedule755::filed(train)?.line104_million_gtm;
        let a = &track.rows[0].stamp;
        let b = &train.rows[0].stamp;
        let f = &a.filing;
        let g = &b.filing;
        if f.source != g.source
            || f.respondent != g.respondent
            || f.fiscal_year_end != g.fiscal_year_end
            || (f.source == "SRC-US-032"
                && (f.revision != g.revision || a.instructions_snapshot != b.instructions_snapshot))
        {
            return Err(refusal(None, "R-1: schedules from different filings"));
        }
        let line6 = |column| {
            track
                .rows
                .iter()
                .find_map(|c| match (c.line, c.column, c.amount) {
                    (6, col, Amount::Number(x)) if col == column => Some(x),
                    _ => None,
                })
                .ok_or_else(|| refusal(None, "720: missing displayed total"))
        };
        let track = Value {
            operand: Operand::Freight,
            snapshot: a.instructions_snapshot,
            table: track.digest.0,
            million_gtm: freight,
        };
        Ok(Self {
            track,
            train: Value {
                operand: Operand::Filed,
                snapshot: b.instructions_snapshot,
                table: train.digest.0,
                million_gtm: filed,
            },
            displayed: Value {
                operand: Operand::Displayed,
                million_gtm: schedule720::products([(line6('b')?, line6('c')?)])?,
                ..track
            },
        })
    }

    pub fn compare(
        &self,
        pair: Pair,
        witness: Option<&PopulationWitness>,
    ) -> Result<Comparison, Error> {
        let operands = pair.0.map(|id| match id {
            Operand::Freight => self.track,
            Operand::Filed => self.train,
            Operand::Displayed => self.displayed,
        });
        let residual = percent(operands[0].million_gtm.exact, operands[1].million_gtm.exact)?;
        let disposition = match witness {
            None => Disposition::ScopeDiscrepancy,
            Some(w) => {
                w.bind(&operands)?;
                let limit = Rational::new(1, 10).map_err(|_| Error::Arithmetic)?;
                if residual >= limit.checked_neg().map_err(|_| Error::Arithmetic)?
                    && residual <= limit
                {
                    Disposition::Pass
                } else {
                    Disposition::Fail
                }
            }
        };
        Ok(Comparison {
            operands,
            disposition,
            residual_percent: residual,
            residual_display: format!("{}%", display(residual, 4)?),
            witness: witness.map(PopulationWitness::id),
        })
    }

    /// Canonical bytes used both for the E-SRC rebuild and step 8 of
    /// r1_720_755. Keep the shortcut outside the registered operand list.
    pub fn known_answers(&self, registry: &Registry) -> Result<Vec<u8>, Error> {
        let result = self.compare(registry.pair("720AD", "755L104")?, None)?;
        let shortcut = self.displayed.million_gtm.exact;
        let reference = self.train.million_gtm.exact;
        let receipt = serde_json::json!({
            "unit":"million_gtm",
            "720AD":display(self.track.million_gtm.exact,2)?,
            "755L104":display(reference,3)?,
            "disposition":result.disposition,
            "residual":result.residual_display,
            "negative_control":{
                "720TOTAL":display(shortcut,2)?,
                "residual":format!("{}%",display(percent(shortcut,reference)?,1)?)
            },
            "snapshots":result.operands.map(|x|x.snapshot),
            "tables":result.operands.map(|x|x.table),
        });
        let mut bytes = serde_json::to_vec(&receipt).map_err(|_| Error::Arithmetic)?;
        bytes.push(b'\n');
        Ok(bytes)
    }
}

fn percent(a: Rational, reference: Rational) -> Result<Rational, Error> {
    if a < Rational::ZERO || reference <= Rational::ZERO {
        return Err(Error::Arithmetic);
    }
    a.checked_sub(reference)
        .and_then(|d| d.checked_div(reference))
        .and_then(|ratio| ratio.checked_mul(Rational::from_integer(100)))
        .map_err(|_| Error::Arithmetic)
}

/// Round once, for display only. The same-population test compares
/// exact values, even if a failing residual would print as 0.1000%.
fn display(x: Rational, decimals: usize) -> Result<String, Error> {
    let scale = 10_i128.pow(decimals as u32);
    let (v, _) = x
        .checked_mul(Rational::from_integer(scale))
        .and_then(|z| z.rounded(Rounding::HalfEven))
        .map_err(|_| Error::Arithmetic)?;
    let sign = if v < 0 { "-" } else { "" };
    let (m, s) = (v.unsigned_abs(), scale.unsigned_abs());
    Ok(format!("{sign}{}.{:0decimals$}", m / s, m % s))
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum Disposition {
    ScopeDiscrepancy,
    Pass,
    Fail,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Comparison {
    pub operands: [Value; 2],
    pub disposition: Disposition,
    pub residual_percent: Rational,
    pub residual_display: String,
    pub witness: Option<&'static str>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopeEvidence {
    snapshot: SnapshotId,
    table: ContentHash,
    synthetic_support: String,
}

/// Both registered witnesses are labelled counterfactuals. There is
/// no established real equivalence between these BNSF populations.
/// Callers may select a known id, never supply their own scope evidence.
#[derive(Debug)]
pub struct PopulationWitness {
    id: &'static str,
    operands: [Operand; 2],
    scope_evidence: [ScopeEvidence; 2],
}

impl PopulationWitness {
    const FIXTURE: &'static str = "test-only-common-population";
    const WORKBOOK: &'static str = "test-only-common-workbook";

    pub fn resolve(name: &str) -> Result<Self, Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fixture {
            id: String,
            operands: [Operand; 2],
            scope_evidence: [ScopeEvidence; 2],
        }
        let (id, raw) = match name {
            Self::FIXTURE => (
                Self::FIXTURE,
                include_str!("../../../../fixtures/ingest/SRC-US-094/1.0/counterfactual.json"),
            ),
            Self::WORKBOOK => (
                Self::WORKBOOK,
                include_str!("../../../../fixtures/ingest/SRC-US-032/1.0/counterfactual.json"),
            ),
            _ => return Err(Error::Witness),
        };
        let f: Fixture = serde_json::from_str(raw).map_err(|_| Error::Witness)?;
        if f.id != name || f.operands != [Operand::Freight, Operand::Filed] {
            return Err(Error::Witness);
        }
        Ok(Self {
            id,
            operands: f.operands,
            scope_evidence: f.scope_evidence,
        })
    }

    pub fn id(&self) -> &'static str {
        self.id
    }

    fn bind(&self, values: &[Value; 2]) -> Result<(), Error> {
        let [a, b] = &self.scope_evidence;
        if a.synthetic_support.is_empty()
            || a.synthetic_support != b.synthetic_support
            || self.operands != values.map(|v| v.operand)
            || self
                .scope_evidence
                .iter()
                .zip(values)
                .any(|(e, v)| e.snapshot != v.snapshot || e.table != v.table)
        {
            return Err(Error::Witness);
        }
        Ok(())
    }
}

//! Typed rows are usable even with every adapter disabled. Schema 0.1 is
//! synthetic freight data for the framework exercise, never a FAF vintage.

use std::collections::{BTreeMap, BTreeSet};

use frr_core::{
    digest::ContentHash,
    money::Money,
    quantity::{DurationMs, Kg, Mm, Rounding},
};
use frr_src::{ColumnSpec, KeySpec};
use serde::{Deserialize, Serialize};

use crate::{CanonicalRow, SchemaContract, SchemaVersion, SrcId};

/// Record a problem on a field without discarding the other observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldFlag {
    Rounded,
    Suspect,
    Missing,
    /// A zero the filing instructions admit only under another condition
    /// (Form 71 speed: the update reason "No Train Traffic").
    SuspectZero,
    /// Valid syntax with an ambiguous meaning (Form 71 speed: 1 mph).
    SuspectLow,
    /// Outside the field's valid range, or contradicting another field.
    Inconsistent,
}

pub type FieldFlags<F> = BTreeMap<F, BTreeSet<FieldFlag>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FreightField {
    Distance,
    Mass,
    Elapsed,
    Charge,
}

/// Natural key within a snapshot. Every flag contributes to the row hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreightRow {
    pub id: u32,
    pub distance: Mm,
    pub mass: Kg,
    pub elapsed: DurationMs,
    pub charge: Money,
    pub flags: FieldFlags<FreightField>,
}

impl CanonicalRow for FreightRow {
    fn key(&self) -> Vec<u8> {
        self.id.to_be_bytes().to_vec()
    }

    fn row_hash(&self) -> ContentHash {
        // Fixed struct order, integers, Money's canonical decimal string, sorted
        // flags. The row bytes are exactly one golden JSONL line without LF.
        ContentHash::hash(
            &serde_json::to_vec(self).expect("freight row has only JSON scalars and named keys"),
        )
    }
}

/// Round once per complete observation, after multiplying by the exact ratio.
pub const MASS_ROUNDING: Rounding = Rounding::HalfEven;

pub fn freight_schema() -> SchemaVersion {
    SchemaVersion {
        source: SrcId::new("SRC-US-066").expect("static source id"),
        major: 0,
        minor: 1,
    }
}

pub fn freight_contract() -> SchemaContract {
    let columns = [
        ("id", "u32", None),
        ("distance", "Mm", Some("mm")),
        ("mass", "Kg", Some("kg")),
        ("elapsed", "DurationMs", Some("ms")),
        ("charge", "Money", Some("USD cents")),
        ("flags", "FieldFlags", None),
    ]
    .into_iter()
    .map(|(name, ty, unit)| ColumnSpec {
        name: name.into(),
        ty: ty.into(),
        unit: unit.map(str::to_owned),
        nullable: false,
        null_tokens: Vec::new(),
    })
    .collect();
    SchemaContract {
        columns,
        keys: vec![KeySpec {
            fields: vec!["id".into()],
            unique_within: "snapshot".into(),
        }],
        ..SchemaContract::default()
    }
}

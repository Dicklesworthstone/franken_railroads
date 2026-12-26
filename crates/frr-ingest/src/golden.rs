//! Compare both a Merkle root and independent expected rows. No test writes
//! to the fixture directory. A changed pin carries its predecessor and reason.

use frr_core::digest::ContentHash;
use serde::Serialize;

use crate::{CanonicalRow, CanonicalTable, TableDigest};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoldenError {
    InvalidDigest,
    StaleTable,
    DigestChanged {
        pinned: TableDigest,
        observed: TableDigest,
    },
    InvalidRow,
    RowsChanged,
    ReasonRequired,
    Unchanged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Golden {
    digest: TableDigest,
    rows: String,
    change: Option<PinChange>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PinChange {
    pub previous: ContentHash,
    pub replacement: ContentHash,
    pub reason: String,
}

fn ordered_rows<R: CanonicalRow + Serialize>(
    table: &CanonicalTable<R>,
) -> Result<String, GoldenError> {
    let mut rows = table
        .rows
        .iter()
        .map(|row| {
            let line = serde_json::to_string(row).map_err(|_| GoldenError::InvalidRow)?;
            Ok((row.key(), row.row_hash(), line))
        })
        .collect::<Result<Vec<_>, GoldenError>>()?;
    rows.sort_unstable();
    let mut result = String::new();
    for (_, _, line) in rows {
        result.push_str(&line);
        result.push('\n');
    }
    Ok(result)
}

impl Golden {
    pub fn load(digest: &str, rows: &str) -> Result<Self, GoldenError> {
        let digest = digest.strip_suffix('\n').unwrap_or(digest);
        Ok(Self {
            digest: TableDigest(digest.parse().map_err(|_| GoldenError::InvalidDigest)?),
            rows: rows.to_owned(),
            change: None,
        })
    }

    pub fn digest(&self) -> TableDigest {
        self.digest
    }
    pub fn rows(&self) -> &str {
        &self.rows
    }
    pub fn change(&self) -> Option<&PinChange> {
        self.change.as_ref()
    }

    pub fn check<R: CanonicalRow + Serialize>(
        &self,
        table: &CanonicalTable<R>,
    ) -> Result<(), GoldenError> {
        if !table.verify() {
            return Err(GoldenError::StaleTable);
        }
        if self.digest != table.digest {
            return Err(GoldenError::DigestChanged {
                pinned: self.digest,
                observed: table.digest,
            });
        }
        if self.rows != ordered_rows(table)? {
            return Err(GoldenError::RowsChanged);
        }
        Ok(())
    }

    /// Propose a new pin without touching the old pin or changing repository files.
    #[must_use = "keep the reason alongside the reviewed pin"]
    pub fn repin<R: CanonicalRow + Serialize>(
        &self,
        table: &CanonicalTable<R>,
        reason: &str,
    ) -> Result<Self, GoldenError> {
        if reason.trim().is_empty() {
            return Err(GoldenError::ReasonRequired);
        }
        if !table.verify() {
            return Err(GoldenError::StaleTable);
        }
        if self.digest == table.digest {
            return Err(GoldenError::Unchanged);
        }
        Ok(Self {
            digest: table.digest,
            rows: ordered_rows(table)?,
            change: Some(PinChange {
                previous: self.digest.0,
                replacement: table.digest.0,
                reason: reason.trim().to_owned(),
            }),
        })
    }
}

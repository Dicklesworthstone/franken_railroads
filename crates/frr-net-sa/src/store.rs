//! One immutable cell per content-addressed page. A graph or a comparison
//! pins its canonical input, and the driver checks the reference again at
//! commit. Both memory and native storage run the same code.
use super::{CanonicalTable, DATABASE, Fault, MicroGraph, QualityMetric, Recipe};
use frr_core::{
    Digest,
    ids::{AnchorRef, CellId},
    lane::{LicenceLane, Taint},
};
use frr_src::taint::ArtifactRead;
use frr_store::compartment::BoundStore;
use frr_store::{
    BlobRef, CanonicalBatch, CellRead, CellWrite, CrossCellRef, GENESIS_COMMIT_REF, IdempotencyKey,
    InlineObject, Lease, ObjectStaging, RegionLimits,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaPageId(pub Digest);
impl SaPageId {
    fn cell(self) -> CellId {
        let mut bytes = b"frr.net.sa.page/1\0".to_vec();
        bytes.extend_from_slice(self.0.as_bytes());
        CellId::from_digest(Digest::hash(&bytes))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub head: SaPageId,
    pub anchor: AnchorRef,
    pub artifact: ArtifactRead,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    taint: Taint,
    body: Body,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Body {
    Canonical(CanonicalTable),
    Micro {
        source: SaPageId,
        graph: MicroGraph,
    },
    Metric {
        source: SaPageId,
        metric: QualityMetric,
    },
}

const TAG: &[u8] = b"frr.net.sa/1\0";

/// A borrowed driver inside a single admitted store dispatch.
pub struct Holdings<'s, S> {
    recipe: &'s Recipe,
    driver: &'s mut S,
}
impl Recipe {
    /// The adapter provides the actual database path relative to its data
    /// root. Call this inside the runtime's native blocking boundary.
    pub fn attach<'s, S: CellRead + Lease + ObjectStaging + BoundStore>(
        &'s self,
        path: &Path,
        driver: &'s mut S,
    ) -> Result<Holdings<'s, S>, Fault> {
        if path.as_os_str() != DATABASE || !driver.admits_share_alike(self.taint()) {
            return Err(Fault::WrongDatabase);
        }
        Ok(Holdings {
            recipe: self,
            driver,
        })
    }
}

impl<S: CellRead + Lease + ObjectStaging> Holdings<'_, S> {
    pub fn insert_canonical(&mut self, table: CanonicalTable) -> Result<Receipt, Fault> {
        table.validate()?;
        self.write(Body::Canonical(table), None)
    }

    pub fn canonical(&self, head: SaPageId) -> Result<CanonicalTable, Fault> {
        match self.page(head)?.0 {
            Body::Canonical(table) => {
                table.validate()?;
                Ok(table)
            }
            _ => Err(Fault::Access),
        }
    }

    pub fn insert_micro(&mut self, source: SaPageId, graph: MicroGraph) -> Result<Receipt, Fault> {
        if !self.recipe.open {
            return Err(Fault::Access);
        }
        let (body, pin) = self.page(source)?;
        let Body::Canonical(table) = body else {
            return Err(Fault::Access);
        };
        table.validate()?;
        graph.validate(&table)?;
        self.write(Body::Micro { source, graph }, Some(pin))
    }

    pub fn micro(&self, head: SaPageId) -> Result<(SaPageId, MicroGraph), Fault> {
        if !self.recipe.open {
            return Err(Fault::Access);
        }
        let Body::Micro { source, graph } = self.page(head)?.0 else {
            return Err(Fault::Access);
        };
        graph.validate(&self.canonical(source)?)?;
        Ok((source, graph))
    }

    /// LIC-8. Store the comparison as a terminal artifact. There is
    /// deliberately no metric-to-recipe reader.
    pub fn record_metric(
        &mut self,
        source: SaPageId,
        metric: QualityMetric,
    ) -> Result<Receipt, Fault> {
        if !self.recipe.open {
            return Err(Fault::Access);
        }
        let (body, pin) = self.page(source)?;
        match body {
            Body::Canonical(table) => table.validate()?,
            Body::Micro { source, graph } => graph.validate(&self.canonical(source)?)?,
            Body::Metric { .. } => return Err(Fault::Access),
        }
        self.write(Body::Metric { source, metric }, Some(pin))
    }

    fn page(&self, head: SaPageId) -> Result<(Body, CrossCellRef), Fault> {
        let cell = head.cell();
        let commit = self.driver.head(cell);
        if commit == GENESIS_COMMIT_REF {
            return Err(Fault::WrongHead);
        }
        let anchor = AnchorRef::from_digest(commit.digest());
        let pin = self.driver.pin(cell, anchor).ok_or(Fault::Corrupt)?;
        let blob = BlobRef::from_content_hash(head.0);
        if pin.head() != commit || pin.cell() != cell || pin.prefix().head_blobs() != [blob].into()
        {
            return Err(Fault::Corrupt);
        }
        let bytes = pin.read_blob(&blob).ok_or(Fault::Corrupt)?;
        if BlobRef::for_bytes(&bytes) != blob {
            return Err(Fault::Corrupt);
        }
        let page: Page = serde_json::from_slice(bytes.strip_prefix(TAG).ok_or(Fault::Corrupt)?)
            .map_err(|_| Fault::Corrupt)?;
        // No reading an object whose recorded attribution or other
        // obligations were omitted from the caller's input manifest.
        if page.taint.lane() != LicenceLane::ShareAlike
            || self.recipe.reads.join(&page.taint) != self.recipe.reads
        {
            return Err(Fault::Access);
        }
        Ok((
            page.body,
            CrossCellRef {
                target_cell: cell,
                target_anchor: anchor,
                blob,
            },
        ))
    }

    fn write(&mut self, body: Body, source: Option<CrossCellRef>) -> Result<Receipt, Fault> {
        let metric = matches!(body, Body::Metric { .. });
        let mut bytes = TAG.to_vec();
        serde_json::to_writer(
            &mut bytes,
            &Page {
                taint: self.recipe.reads.clone(),
                body,
            },
        )
        .map_err(|_| Fault::InvalidHoldings)?;
        let blob = BlobRef::for_bytes(&bytes);
        let head = SaPageId(blob.digest());
        let cell = head.cell();
        // Reusing a page still checks its committed bytes. An exact retry
        // must not reserve an additional staged object.
        let anchor = if self.driver.head(cell) != GENESIS_COMMIT_REF {
            self.page(head)?.1.target_anchor
        } else {
            let mut batch = CanonicalBatch::new(vec![head.0]);
            if let Some(reference) = source {
                batch = batch.with_cross_cell_ref(reference);
            }
            let mut reservation = None;
            let result = (|| {
                batch = if bytes.len() <= RegionLimits::default().max_inline_object_bytes {
                    batch.with_inline(InlineObject::new(bytes))
                } else {
                    let r = self
                        .driver
                        .reserve(cell, vec![blob])
                        .map_err(Fault::Object)?;
                    let staged = self
                        .driver
                        .install(reservation.insert(r), &bytes)
                        .map_err(Fault::Object)?;
                    self.driver.persist(&staged).map_err(Fault::Object)?;
                    batch.with_staged(staged)
                };
                let (mut writer, _) = self.driver.acquire(cell).map_err(Fault::Cell)?;
                writer
                    .commit(CellWrite {
                        expected: GENESIS_COMMIT_REF,
                        proposal: batch,
                        key: IdempotencyKey::from_digest(head.0),
                    })
                    .map_err(Fault::Cell)
            })();
            if let Some(r) = reservation
                && self
                    .driver
                    .active_reservations(cell)
                    .iter()
                    .any(|a| a.id() == r.id())
            {
                self.driver.abandon(&r).map_err(Fault::Object)?;
            }
            AnchorRef::from_digest(result?.digest())
        };
        Ok(Receipt {
            head,
            anchor,
            artifact: ArtifactRead {
                artifact: format!("frr.net.sa/1/{}", head.0),
                taint: self.recipe.reads.clone(),
                lic8_metric: metric,
            },
        })
    }
}

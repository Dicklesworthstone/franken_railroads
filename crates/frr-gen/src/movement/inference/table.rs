use super::*;
use crate::movement::{
    accounting::{
        AccountingError, MileageCoverage, SupportInterval, SupportTotals,
        account_movements_with_coverage,
    },
    projection::{ProjectionError, SpanTraffic, project_span_traffic},
};
use frr_core::quantity::KgMm;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Movement {
    pub train: EntityKey,
    pub service: EntityKey,
    pub gross_mass: Kg,
    pub length: Mm,
    pub passage: Passage,
}

impl Movement {
    /// Fixed width fields except for the length-delimited schema span.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let p = self.passage;
        let mut bytes = self.train.to_bytes().to_vec();
        bytes.extend(self.service.to_bytes());
        bytes.extend(self.gross_mass.get().to_be_bytes());
        bytes.extend(self.length.get().to_be_bytes());
        bytes.extend(p.from.to_bytes());
        bytes.extend(p.to.to_bytes());
        for t in [p.enter, p.exit, p.clear] {
            bytes.extend(t.to_bytes());
        }
        let span = p.span.canonical_bytes();
        bytes.extend((span.len() as u64).to_be_bytes());
        bytes.extend(span);
        bytes
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub struct FailedGeneration {
    pub services: [EntityKey; 2],
    pub attempt: u32,
    pub cause: &'static str,
    pub sidings_examined: usize,
    pub shorter_mm: u64,
}

/// Evaluator-side only. No public serialization on the world handle.
pub struct MovementTable {
    algorithm: Digest,
    spans: BTreeSet<Digest>,
    pub(super) rows: Vec<Movement>,
    pub(super) failures: Vec<FailedGeneration>,
    exposure: KgMm,
}

impl MovementTable {
    pub(super) fn new(algorithm: Digest, graph: &Graph) -> Self {
        let spans = graph
            .spans()
            .iter()
            .map(|s| Digest::hash(&s.canonical_bytes()))
            .collect();
        Self {
            algorithm,
            spans,
            rows: Vec::new(),
            failures: Vec::new(),
            exposure: KgMm::ZERO,
        }
    }

    pub(crate) fn covers(&self, span: SpanRef) -> bool {
        self.spans.contains(&Digest::hash(&span.canonical_bytes()))
    }

    pub(super) fn finish(&mut self) -> Result<(), WorldError> {
        self.rows
            .sort_by_key(|m| (m.train, m.passage.enter, m.service));
        // Reject any residual overlapping occupation, including an opposing
        // pair the section scheduler could not represent. Rear clearance is
        // the exclusive end of occupation.
        let mut occupied = BTreeMap::<_, Vec<_>>::new();
        for m in &self.rows {
            let p = m.passage;
            if p.enter >= p.exit || p.exit > p.clear {
                return Err(invalid("invalid movement time"));
            }
            occupied
                .entry(p.span.canonical_bytes())
                .or_default()
                .push((p.enter, p.clear));
            self.exposure = m
                .gross_mass
                .checked_mul_mm(p.span.length())
                .and_then(|d| self.exposure.checked_add(d))
                .map_err(|_| invalid("movement kg·mm overflow"))?;
        }
        for times in occupied.values_mut() {
            times.sort_unstable();
            if times.windows(2).any(|w| w[0].1 > w[1].0) {
                return Err(invalid("conflicting single-track occupations"));
            }
        }
        Ok(())
    }

    pub fn rows(&self) -> &[Movement] {
        &self.rows
    }

    pub fn failures(&self) -> &[FailedGeneration] {
        &self.failures
    }

    pub fn algorithm(&self) -> Digest {
        self.algorithm
    }

    pub fn mass_distance(&self) -> KgMm {
        self.exposure
    }

    pub fn digest(&self) -> Result<Digest, WorldError> {
        // One row hash per canonical traversal, in schedule order. Do not
        // use Debug, host-endian integers, or a platform-sized struct image.
        let rows: Vec<_> = self
            .rows
            .iter()
            .map(|r| Digest::hash(&r.canonical_bytes()))
            .collect();
        root(
            "frr.movement.table/v1",
            (self.algorithm, &self.failures, rows, self.exposure),
        )
    }

    pub fn totals_by_coverage<K: Copy + Ord>(
        &self,
        cuts: impl IntoIterator<Item = (SupportInterval<K>, MileageCoverage)>,
    ) -> Result<BTreeMap<K, SupportTotals>, AccountingError<K>> {
        account_movements_with_coverage(
            cuts,
            self.rows.iter().map(|m| (m.passage.span, m.gross_mass)),
        )
    }

    pub fn project(
        &self,
        span: SpanRef,
        windows: &[TickInterval],
    ) -> Result<Vec<SpanTraffic>, ProjectionError> {
        project_span_traffic(
            span,
            windows,
            self.rows.iter().map(|m| (m.passage, m.gross_mass)),
        )
    }
}

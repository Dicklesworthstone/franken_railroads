//! Map projected corridor intervals onto A1's *source* measures.
//! Authorization and table verification belong to the projector. This
//! reducer only accounts for supplied support in an exact geometry frame.
use super::{Carrier, CarrierLink, SourceArc, flipped};
use frr_core::{ContentHash, quantity::Mm};
use frr_net_schema::{
    GeometryVersionId, LinkShape, LinkVersionRef, SchemaError, SpanRef, TrackSlot,
};
use std::collections::BTreeMap;

/// Dated traversal and lineage transfers use exactly the same oriented
/// intervals and table digest to name a link's coordinate frame.
pub fn link_version(
    l: &CarrierLink,
    table: frr_ingest::TableDigest,
) -> Option<(LinkVersionRef, Mm)> {
    if l.arcs.len() != l.measures.len() || l.arcs.is_empty() {
        return None;
    }
    let mut bytes = b"frr.net.narn.geometry.v1\0".to_vec();
    bytes.extend(table.0.as_bytes());
    bytes.extend(l.id.to_bytes());
    let mut length = 0u64;
    for ((arc, forward), measure) in l.arcs.iter().zip(&l.measures) {
        if measure.from >= measure.to {
            return None;
        }
        bytes.extend(arc.to_be_bytes());
        bytes.push(u8::from(*forward));
        bytes.extend(measure.from.get().to_be_bytes());
        bytes.extend(measure.to.get().to_be_bytes());
        length = length.checked_add(measure.length().get())?;
    }
    let reference = LinkVersionRef {
        link: l.id,
        geometry_version: GeometryVersionId::new(ContentHash::hash(&bytes)),
    };
    Some((reference, Mm::new(length)))
}

#[derive(Clone, Copy)]
struct Part {
    key: u32,
    start: u64,
    end: u64,
    low: u64,
    high: u64,
    reversed: bool,
}

impl Part {
    fn clip(self, from: u64, to: u64) -> (u32, u64, u64) {
        let lo = from.max(self.start) - self.start;
        let hi = to.min(self.end) - self.start;
        if self.reversed {
            (self.key, self.high - hi, self.high - lo)
        } else {
            (self.key, self.low + lo, self.low + hi)
        }
    }
}

impl Carrier {
    /// Like [Self::footprints], restricted to the spans in a projected
    /// corridor. Keep duplicate pieces for the multiplicity sweep. Never
    /// reinterpret an old measure against another table or alignment.
    pub fn span_footprints(
        &self,
        arcs: &[SourceArc],
        table: frr_ingest::TableDigest,
        spans: &[SpanRef],
    ) -> Result<Vec<(u32, u64, u64)>, SchemaError> {
        let source: BTreeMap<_, _> = arcs.iter().map(|a| (a.key, a)).collect();
        if source.len() != arcs.len() {
            return Err(SchemaError::InvalidMeasure);
        }
        let mut by_link = BTreeMap::<_, Vec<_>>::new();
        for span in spans {
            if span.track() != TrackSlot::Corridor {
                return Err(SchemaError::InvalidMeasure);
            }
            by_link.entry(span.link().link).or_default().push(span);
        }
        let mut out = Vec::new();
        let mut parts = Vec::new();
        for link in &self.links {
            let Some(selected) = by_link.remove(&link.id) else {
                continue;
            };
            let invalid = SchemaError::InconsistentGeometry(link.id);
            let Some((version, length)) = link_version(link, table) else {
                return Err(invalid);
            };
            let period = matches!(link.shape, LinkShape::Closed { .. }).then_some(length);
            parts.clear();
            let mut start = 0;
            for (&(key, forward), m) in link.arcs.iter().zip(&link.measures) {
                let Some(arc) = source.get(&key) else {
                    return Err(invalid);
                };
                if m.to > arc.length {
                    return Err(invalid);
                }
                // link_version already checked the total in u64.
                let end = start + m.length().get();
                parts.push(Part {
                    key,
                    start,
                    end,
                    low: m.from.get(),
                    high: m.to.get(),
                    reversed: forward == flipped(arc),
                });
                start = end;
            }
            let mut append = |from: u64, to: u64| {
                if from == to {
                    return;
                }
                let first = parts.partition_point(|p| p.end <= from);
                for p in parts[first..].iter().take_while(|p| p.start < to) {
                    out.push(p.clip(from, to));
                }
            };
            for span in selected {
                if span.link() != version
                    || span.start().period() != period
                    || span.end().period() != period
                {
                    return Err(invalid);
                }
                let (from, to) = (span.start().offset().get(), span.end().offset().get());
                if from >= length.get() || to > length.get() {
                    return Err(SchemaError::InvalidMeasure);
                }
                if from > to {
                    append(from, length.get());
                    append(0, to);
                } else {
                    append(from, to);
                }
            }
        }
        if let Some((&id, _)) = by_link.first_key_value() {
            return Err(SchemaError::MissingLink(id));
        }
        Ok(out)
    }
}

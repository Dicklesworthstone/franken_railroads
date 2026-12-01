use crate::{
    AnchorId, LinkId, Measure, SchemaError, SpanRef,
    span::{order_spans, read_spans},
    wire::{self, Reader},
};
use frr_core::ContentHash;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Macro,
    Meso,
    Micro,
}

/// Physical incidence of one projected or generated network. Each link is
/// distinct, even between the same two anchors. A self-loop has equal ends.
/// Edge endpoint order is meaningful (orientation along increasing measure).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    level: Level,
    anchors: Vec<AnchorId>,
    edges: Vec<(LinkId, AnchorId, AnchorId)>,
    spans: Vec<SpanRef>,
}

impl Graph {
    pub fn new(
        level: Level,
        mut anchors: Vec<AnchorId>,
        mut edges: Vec<(LinkId, AnchorId, AnchorId)>,
        mut spans: Vec<SpanRef>,
    ) -> Result<Self, SchemaError> {
        anchors.sort_unstable();
        if let Some(pair) = anchors.windows(2).find(|p| p[0] == p[1]) {
            return Err(SchemaError::DuplicateAnchor(pair[0]));
        }
        edges.sort_unstable_by_key(|e| e.0);
        let mut last = None;
        for &(link, from, to) in &edges {
            if last == Some(link) {
                return Err(SchemaError::DuplicateLink(link));
            }
            for endpoint in [from, to] {
                if anchors.binary_search(&endpoint).is_err() {
                    return Err(SchemaError::MissingAnchor(endpoint));
                }
            }
            last = Some(link);
        }
        order_spans(&mut spans)?;
        for span in &spans {
            let id = span.link().link;
            let index = edges
                .binary_search_by_key(&id, |e| e.0)
                .map_err(|_| SchemaError::MissingLink(id))?;
            let (_, from, to) = edges[index];
            if (from == to) != matches!(span.start(), Measure::Circular { .. }) {
                return Err(SchemaError::InconsistentGeometry(id));
            }
        }
        Ok(Self {
            level,
            anchors,
            edges,
            spans,
        })
    }

    pub fn level(&self) -> Level {
        self.level
    }
    pub fn anchors(&self) -> &[AnchorId] {
        &self.anchors
    }
    pub fn edges(&self) -> &[(LinkId, AnchorId, AnchorId)] {
        &self.edges
    }
    pub fn spans(&self) -> &[SpanRef] {
        &self.spans
    }

    const TAG: &'static [u8] = b"frr.net.graph.v1\0";

    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        out.push(match self.level {
            Level::Macro => 0,
            Level::Meso => 1,
            Level::Micro => 2,
        });
        wire::count(&mut out, self.anchors.len());
        for anchor in &self.anchors {
            out.extend_from_slice(&anchor.to_bytes());
        }
        wire::count(&mut out, self.edges.len());
        for (link, from, to) in &self.edges {
            out.extend_from_slice(&link.to_bytes());
            out.extend_from_slice(&from.to_bytes());
            out.extend_from_slice(&to.to_bytes());
        }
        wire::count(&mut out, self.spans.len());
        for &span in &self.spans {
            span.write(&mut out);
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let level = match r.byte()? {
            0 => Level::Macro,
            1 => Level::Meso,
            2 => Level::Micro,
            _ => return Err(SchemaError::InvalidEncoding),
        };
        let n = r.count(16)?;
        let mut anchors = Vec::with_capacity(n);
        for _ in 0..n {
            let anchor = AnchorId::new(u128::from_be_bytes(r.array()?));
            if anchors.last().is_some_and(|p| *p >= anchor) {
                return Err(SchemaError::InvalidEncoding);
            }
            anchors.push(anchor);
        }
        let n = r.count(48)?;
        let mut edges: Vec<(LinkId, AnchorId, AnchorId)> = Vec::with_capacity(n);
        for _ in 0..n {
            let link = LinkId::from_bytes(r.array()?);
            if edges.last().is_some_and(|p| p.0 >= link) {
                return Err(SchemaError::InvalidEncoding);
            }
            let from = AnchorId::new(u128::from_be_bytes(r.array()?));
            let to = AnchorId::new(u128::from_be_bytes(r.array()?));
            edges.push((link, from, to));
        }
        let spans = read_spans(&mut r)?;
        r.finish()?;
        Self::new(level, anchors, edges, spans)
    }

    pub fn digest(&self) -> ContentHash {
        ContentHash::hash(&self.canonical_bytes())
    }
}

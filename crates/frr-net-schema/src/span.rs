use crate::{
    AnchorId, LinkId, SchemaError,
    wire::{self, Reader},
};
use frr_core::{ContentHash, quantity::Mm};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    Canonical,
    Reversed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkShape {
    Open {
        from: AnchorId,
        to: AnchorId,
    },
    Closed {
        at: AnchorId,
        orientation: Orientation,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GeometryVersionId(ContentHash);
impl GeometryVersionId {
    pub const fn new(digest: ContentHash) -> Self {
        Self(digest)
    }
    pub const fn digest(self) -> ContentHash {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LinkVersionRef {
    pub link: LinkId,
    pub geometry_version: GeometryVersionId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrackKey(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SidingKey(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TrackSlot {
    Corridor,
    Main(u8),
    Siding(SidingKey),
    Yard(TrackKey),
    Industry(TrackKey),
}

impl TrackSlot {
    fn write(self, out: &mut Vec<u8>) {
        match self {
            Self::Corridor => out.push(0),
            Self::Main(main) => out.extend_from_slice(&[1, main]),
            Self::Siding(key) => {
                out.push(2);
                out.extend_from_slice(&key.0.to_be_bytes());
            }
            Self::Yard(key) => {
                out.push(3);
                out.extend_from_slice(&key.0.to_be_bytes());
            }
            Self::Industry(key) => {
                out.push(4);
                out.extend_from_slice(&key.0.to_be_bytes());
            }
        }
    }
    fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        Ok(match r.byte()? {
            0 => Self::Corridor,
            1 => Self::Main(r.byte()?),
            2 => Self::Siding(SidingKey(r.u64()?)),
            3 => Self::Yard(TrackKey(r.u64()?)),
            4 => Self::Industry(TrackKey(r.u64()?)),
            _ => return Err(SchemaError::InvalidEncoding),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    Linear { s: Mm },
    Circular { s: Mm, period: Mm },
}

impl Measure {
    fn offset(self) -> Mm {
        match self {
            Self::Linear { s } | Self::Circular { s, .. } => s,
        }
    }
    fn period(self) -> Option<Mm> {
        match self {
            Self::Linear { .. } => None,
            Self::Circular { period, .. } => Some(period),
        }
    }
}

/// A nonempty half-open span in one pinned coordinate system. For a closed
/// link [0, period) is the full loop. Other spans ending at the seam end at 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpanRef {
    link: LinkVersionRef,
    s0: Measure,
    s1: Measure,
    track: TrackSlot,
}

impl SpanRef {
    pub fn linear(
        link: LinkVersionRef,
        start: Mm,
        end: Mm,
        track: TrackSlot,
    ) -> Result<Self, SchemaError> {
        if start >= end {
            return Err(SchemaError::InvalidInterval);
        }
        Ok(Self {
            link,
            s0: Measure::Linear { s: start },
            s1: Measure::Linear { s: end },
            track,
        })
    }

    pub fn circular(
        link: LinkVersionRef,
        start: Mm,
        end: Mm,
        period: Mm,
        track: TrackSlot,
    ) -> Result<Self, SchemaError> {
        if start >= period || end > period || start == end || (end == period && start != Mm::ZERO) {
            return Err(SchemaError::InvalidMeasure);
        }
        Ok(Self {
            link,
            s0: Measure::Circular { s: start, period },
            s1: Measure::Circular { s: end, period },
            track,
        })
    }

    pub fn link(self) -> LinkVersionRef {
        self.link
    }
    pub fn start(self) -> Measure {
        self.s0
    }
    pub fn end(self) -> Measure {
        self.s1
    }
    pub fn track(self) -> TrackSlot {
        self.track
    }
    pub fn length(self) -> Mm {
        let a = self.s0.offset().get();
        let b = self.s1.offset().get();
        Mm::new(match self.s0 {
            Measure::Circular { period, .. } if b < a => (period.get() - a) + b,
            _ => b - a,
        })
    }

    pub(crate) fn write(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.link.link.to_bytes());
        out.extend_from_slice(self.link.geometry_version.0.as_bytes());
        match self.s0.period() {
            None => out.push(0),
            Some(period) => {
                out.push(1);
                out.extend_from_slice(&period.get().to_be_bytes());
            }
        }
        out.extend_from_slice(&self.s0.offset().get().to_be_bytes());
        out.extend_from_slice(&self.s1.offset().get().to_be_bytes());
        self.track.write(out);
    }

    pub(crate) fn read(r: &mut Reader<'_>) -> Result<Self, SchemaError> {
        let link = LinkVersionRef {
            link: LinkId::from_bytes(r.array()?),
            geometry_version: GeometryVersionId(r.digest()?),
        };
        let period = match r.byte()? {
            0 => None,
            1 => Some(Mm::new(r.u64()?)),
            _ => return Err(SchemaError::InvalidEncoding),
        };
        let start = Mm::new(r.u64()?);
        let end = Mm::new(r.u64()?);
        let track = TrackSlot::read(r)?;
        match period {
            None => Self::linear(link, start, end, track),
            Some(period) => Self::circular(link, start, end, period, track),
        }
    }

    const TAG: &'static [u8] = b"frr.net.span.v1\0";
    pub fn canonical_bytes(self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        self.write(&mut out);
        out
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let value = Self::read(&mut r)?;
        r.finish()?;
        Ok(value)
    }

    pub(crate) fn order_key(self) -> (LinkId, Mm, TrackSlot, Mm) {
        (
            self.link.link,
            self.s0.offset(),
            self.track,
            self.s1.offset(),
        )
    }
}

/// Validate a common coordinate frame and disjoint coverage on each track.
/// Splitting each seam-crossing span into at most two linear pieces makes the
/// same adjacent-pair overlap check work for both open and circular links.
pub(crate) fn order_spans(members: &mut [SpanRef]) -> Result<(), SchemaError> {
    members.sort_unstable_by_key(|s| s.order_key());
    let mut pieces = Vec::with_capacity(members.len());
    for (i, &span) in members.iter().enumerate() {
        if i > 0 {
            let prev = members[i - 1];
            if prev.link.link == span.link.link
                && (prev.link != span.link || prev.s0.period() != span.s0.period())
            {
                return Err(SchemaError::InconsistentGeometry(span.link.link));
            }
        }
        let (start, end) = (span.s0.offset(), span.s1.offset());
        let key = (span.link.link, span.track);
        if let Measure::Circular { period, .. } = span.s0
            && end < start
        {
            pieces.push((key, start, period));
            if end != Mm::ZERO {
                pieces.push((key, Mm::ZERO, end));
            }
        } else {
            pieces.push((key, start, end));
        }
    }
    pieces.sort_unstable();
    for pair in pieces.windows(2) {
        let [(a, _, end), (b, start, _)] = pair else {
            unreachable!()
        };
        if a == b && start < end {
            return Err(SchemaError::OverlappingSpans(a.0));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanSetBasis {
    Projection(ContentHash),
    Selector(ContentHash),
    Explicit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpanSet {
    members: Vec<SpanRef>,
    basis: SpanSetBasis,
}

impl SpanSet {
    const TAG: &'static [u8] = b"frr.net.spanset.v1\0";

    pub fn new(mut members: Vec<SpanRef>, basis: SpanSetBasis) -> Result<Self, SchemaError> {
        order_spans(&mut members)?;
        Ok(Self { members, basis })
    }
    pub fn members(&self) -> &[SpanRef] {
        &self.members
    }
    pub fn basis(&self) -> SpanSetBasis {
        self.basis
    }
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Self::TAG.to_vec();
        match self.basis {
            SpanSetBasis::Explicit => out.push(0),
            SpanSetBasis::Projection(digest) => {
                out.push(1);
                out.extend_from_slice(digest.as_bytes());
            }
            SpanSetBasis::Selector(digest) => {
                out.push(2);
                out.extend_from_slice(digest.as_bytes());
            }
        }
        wire::count(&mut out, self.members.len());
        for &span in &self.members {
            span.write(&mut out);
        }
        out
    }
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SchemaError> {
        let mut r = Reader::new(bytes, Self::TAG)?;
        let basis = match r.byte()? {
            0 => SpanSetBasis::Explicit,
            1 => SpanSetBasis::Projection(r.digest()?),
            2 => SpanSetBasis::Selector(r.digest()?),
            _ => return Err(SchemaError::InvalidEncoding),
        };
        let members = read_spans(&mut r)?;
        r.finish()?;
        Self::new(members, basis)
    }
}

pub(crate) fn read_spans(r: &mut Reader<'_>) -> Result<Vec<SpanRef>, SchemaError> {
    let n = r.count(66)?; // link, version, measure tag, start, end, track tag
    let mut spans: Vec<SpanRef> = Vec::with_capacity(n);
    for _ in 0..n {
        let span = SpanRef::read(r)?;
        if spans
            .last()
            .is_some_and(|p| p.order_key() >= span.order_key())
        {
            return Err(SchemaError::InvalidEncoding);
        }
        spans.push(span);
    }
    Ok(spans)
}

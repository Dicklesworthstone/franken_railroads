//! Crossing support. Sharing a mark cannot resolve distinct corridors.
use frr_ingest::{CanonicalRow, form71::Form71Row, narn::NarnArc};
use frr_net_schema::{ExclusionReason as Reason, LinkShape};

use super::{
    Decision, Observation, Position, Witness,
    geometry::{Hit, Index, SNAP},
};
use crate::{geodesy::cartesian_mm, narn::quantum};

// M0 uses exact observed marks in the same release. Missing and placeholder
// marks are not a shared holder. Do not infer an A4 alias or parent group.
fn marks(arc: &NarnArc) -> impl Iterator<Item = &str> {
    arc.owner_candidates
        .iter()
        .chain(arc.trackage_rights.iter().take(3))
        .map(|s| s.trim())
        .filter(|s| !matches!(*s, "" | "#N\\A" | "#N/A" | "N/A" | "UNK" | "UNKNOWN"))
}

pub(super) fn shared(a: &NarnArc, b: &NarnArc) -> bool {
    marks(a).any(|x| marks(b).any(|y| x == y))
}

fn corridor(a: Hit<'_>, b: Hit<'_>) -> bool {
    match (a.shape, b.shape) {
        (LinkShape::Open { from: x, to: y }, LinkShape::Open { from: s, to: t }) => {
            ((x == s && y == t) || (x == t && y == s)) && shared(a.arc, b.arc)
        }
        _ => false,
    }
}

fn classify(position: Position, hits: &[Hit<'_>]) -> Decision {
    if position != Position::AtGrade {
        if cfg!(feature = "mut-linkage-ignore-position")
            && matches!(position, Position::RailUnder | Position::RailOver)
        {
            eprintln!("MUTANT_ACTIVATED: mut-linkage-ignore-position (ignore crossing position)");
        } else {
            return Decision::Unmatched;
        }
    }
    let Some(first) = hits.first() else {
        return Decision::Unmatched;
    };
    let nearest = first.candidate.distance.get();
    if nearest > SNAP {
        return Decision::Unmatched;
    }
    let window = 2 * nearest + 10_000;
    let plausible = &hits[..hits.partition_point(|h| h.candidate.distance.get() <= window)];
    for (i, a) in plausible.iter().enumerate() {
        if plausible[..i].iter().any(|&b| !corridor(*a, b)) {
            return Decision::Ambiguous;
        }
    }
    Decision::Unique
}

pub(super) fn crossing(
    index: &Index<'_>,
    row: &Form71Row,
    duplicate: bool,
    conflict: bool,
) -> Observation {
    let position = match row.place.position.as_str() {
        "1" => Position::AtGrade,
        "2" => Position::RailUnder,
        "3" => Position::RailOver,
        _ => Position::Unspecified,
    };
    let mut hits = Vec::new();
    let number = row.key.crossing.trim();
    let vertex = quantum(&row.place.longitude).zip(quantum(&row.place.latitude));
    let decision = if number.is_empty() {
        Decision::Excluded(Reason::Sentinel)
    } else if duplicate {
        Decision::Excluded(Reason::DuplicateSourceRow)
    } else if conflict {
        Decision::Ambiguous
    } else if row.reason == "Closed" {
        Decision::Excluded(Reason::Closed)
    } else if vertex == Some((0, 0)) {
        Decision::Excluded(Reason::Sentinel)
    } else if let Some(p) = vertex.and_then(|(x, y)| cartesian_mm([x, y])) {
        hits = index.near(p, None);
        classify(position, &hits)
    } else {
        Decision::Excluded(Reason::NoGeometry)
    };
    Observation {
        row: row.row_hash(),
        witness: Witness::Crossing {
            number: number.into(),
            position,
        },
        decision,
        candidates: hits.into_iter().map(|h| h.candidate).collect(),
    }
}

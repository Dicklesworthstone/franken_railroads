//! Evaluation-side traffic totals on one pinned span and half-open time windows.
//! Each passage counts once at head entry. Train occupation continues until
//! rear clearance, including dwell, and can extend into later windows.

use super::corridor::{Passage, Timetable};
use frr_core::{
    quantity::{DurationMs, Kg},
    time::TickInterval,
};
use frr_net_schema::{LinkVersionRef, SpanRef};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpanTraffic {
    pub window: TickInterval,
    pub entries: u64,
    /// Sum of gross train mass for head entries in this window.
    pub gross_mass: Kg,
    /// Sum of each train's time on this span inside this window.
    pub train_time: DurationMs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectionError {
    InvalidWindow {
        index: usize,
    },
    InvalidPassage {
        link: LinkVersionRef,
    },
    GeometryMismatch {
        expected: LinkVersionRef,
        found: LinkVersionRef,
    },
    Overflow,
}

impl std::fmt::Display for ProjectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "span traffic projection: {self:?}")
    }
}
impl std::error::Error for ProjectionError {}

/// Aggregate entries, gross kg and train-ms for an exact infrastructure span.
/// Supply nonempty, chronologically ordered, disjoint windows. Gaps are
/// allowed. Each requested window has a row, including windows with no trains.
/// A traversal in either direction uses its schema-normalized span identity.
pub fn project_span_traffic(
    span: SpanRef,
    windows: &[TickInterval],
    movements: impl IntoIterator<Item = (Passage, Kg)>,
) -> Result<Vec<SpanTraffic>, ProjectionError> {
    let mut rows = Vec::with_capacity(windows.len());
    for (index, &window) in windows.iter().enumerate() {
        if window.is_empty() || (index > 0 && windows[index - 1].end > window.start) {
            return Err(ProjectionError::InvalidWindow { index });
        }
        rows.push(SpanTraffic {
            window,
            entries: 0,
            gross_mass: Kg::ZERO,
            train_time: DurationMs::ZERO,
        });
    }
    for (passage, mass) in movements {
        if passage.span.link().link == span.link().link && passage.span.link() != span.link() {
            return Err(ProjectionError::GeometryMismatch {
                expected: span.link(),
                found: passage.span.link(),
            });
        }
        if passage.span != span {
            continue;
        }
        if passage.enter >= passage.exit || passage.exit > passage.clear {
            return Err(ProjectionError::InvalidPassage { link: span.link() });
        }
        let first = windows.partition_point(|win| win.end <= passage.enter);
        for row in &mut rows[first..] {
            if row.window.start >= passage.clear {
                break;
            }
            if row.window.contains(passage.enter) {
                row.entries = row
                    .entries
                    .checked_add(1)
                    .ok_or(ProjectionError::Overflow)?;
                row.gross_mass = row
                    .gross_mass
                    .checked_add(mass)
                    .map_err(|_| ProjectionError::Overflow)?;
            }
            let enter = passage.enter.max(row.window.start);
            let clear = passage.clear.min(row.window.end);
            let elapsed = clear.get().abs_diff(enter.get());
            row.train_time = row
                .train_time
                .checked_add(DurationMs::new(elapsed))
                .map_err(|_| ProjectionError::Overflow)?;
        }
    }
    Ok(rows)
}

impl Timetable {
    pub fn span_traffic(
        &self,
        span: SpanRef,
        windows: &[TickInterval],
        east_mass: Kg,
        west_mass: Kg,
    ) -> Result<Vec<SpanTraffic>, ProjectionError> {
        let east = self.east.iter().map(|&p| (p, east_mass));
        let west = self.west.iter().map(|&p| (p, west_mass));
        project_span_traffic(span, windows, east.chain(west))
    }
}

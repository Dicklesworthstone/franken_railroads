//! Evaluation-side traffic totals on one pinned span and half-open time windows.
//! Each passage counts once at head entry. Train occupation continues until
//! rear clearance, including dwell, and can extend into later windows.

use super::corridor::{Passage, Timetable};
use frr_core::{
    quantity::{DurationMs, Kg},
    time::{Tick, TickInterval},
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

/// Observations of a passage up to a replay cut. An entered train may still
/// have its head on this span, or just its rear. Neither is a predicted exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObservedPassage {
    pub span: SpanRef,
    pub enter: Tick,
    pub exit: Option<Tick>,
    pub clear: Option<Tick>,
    pub mass: Kg,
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
    project_observed_traffic(
        span,
        windows,
        Tick::new(i64::MAX),
        movements.into_iter().map(|(p, mass)| ObservedPassage {
            span: p.span,
            enter: p.enter,
            exit: Some(p.exit),
            clear: Some(p.clear),
            mass,
        }),
    )
}

/// Aggregate a committed prefix using the same conventions as a full
/// timetable. Events at `through` are included if present. Elapsed time
/// stops at that tick, even when a rear clearance has yet to commit.
pub fn project_observed_traffic(
    span: SpanRef,
    windows: &[TickInterval],
    through: Tick,
    movements: impl IntoIterator<Item = ObservedPassage>,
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
    for passage in movements {
        if passage.span.link().link == span.link().link && passage.span.link() != span.link() {
            return Err(ProjectionError::GeometryMismatch {
                expected: span.link(),
                found: passage.span.link(),
            });
        }
        if passage.span != span {
            continue;
        }
        let until = passage.clear.unwrap_or(through);
        if until > through
            || passage.enter > until
            || passage.clear.is_some() && passage.exit.is_none()
            || passage
                .exit
                .is_some_and(|exit| exit <= passage.enter || exit > until)
        {
            return Err(ProjectionError::InvalidPassage { link: span.link() });
        }
        let first = windows.partition_point(|win| win.end <= passage.enter);
        for row in &mut rows[first..] {
            // An entry at the cut counts even before one millisecond has
            // elapsed. A clearance on a boundary adds no time after it.
            if row.window.start > until {
                break;
            }
            if row.window.contains(passage.enter) {
                row.entries = row
                    .entries
                    .checked_add(1)
                    .ok_or(ProjectionError::Overflow)?;
                row.gross_mass = row
                    .gross_mass
                    .checked_add(passage.mass)
                    .map_err(|_| ProjectionError::Overflow)?;
            }
            let enter = passage.enter.max(row.window.start);
            let clear = until.min(row.window.end);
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

//! Compare unions by geometry revision, track slot and role. Do not sum
//! lengths: an overlap can conceal a missing interval of exactly that length.
use super::*;
use frr_net_schema::{LinkVersionRef, PointRef, TrackSlot};
use std::collections::BTreeMap;

type Axis = (LinkVersionRef, TrackSlot, SpanRole);
type Runs = BTreeMap<Axis, (Option<u64>, Vec<(u64, u64)>)>;

fn normalize(spans: impl IntoIterator<Item = MappedSpan>) -> Result<Runs> {
    let mut axes = Runs::new();
    for MappedSpan { span, role } in spans {
        let start = span.start().offset().get();
        let end = span.end().offset().get();
        let period = span.start().period().map(|p| p.get());
        let (prior, runs) = axes
            .entry((span.link(), span.track(), role))
            .or_insert((period, Vec::new()));
        if *prior != period {
            return Err(RegistryError::IncompatibleMeasure);
        }
        if start > end {
            runs.push((start, period.ok_or(RegistryError::IncompatibleMeasure)?));
            if end != 0 {
                runs.push((0, end));
            }
        } else {
            runs.push((start, end));
        }
    }
    if axes.is_empty() {
        return Err(RegistryError::EmptyCoverage);
    }
    for (_, runs) in axes.values_mut() {
        runs.sort_unstable();
        let mut merged: Vec<(u64, u64)> = Vec::new();
        for (start, end) in runs.drain(..) {
            if let Some(last) = merged.last_mut() {
                if start < last.1 {
                    return Err(RegistryError::Overlap);
                }
                if start == last.1 {
                    last.1 = end;
                    continue;
                }
            }
            merged.push((start, end));
        }
        *runs = merged;
    }
    Ok(axes)
}

pub(crate) fn validate(spans: &[MappedSpan]) -> Result<()> {
    normalize(spans.iter().copied()).map(|_| ())
}

/// Check only the designated assignment cohort. Different physical assets
/// may legitimately overlap in the common track ledger.
pub fn exact_coverage(
    actual: impl IntoIterator<Item = MappedSpan>,
    required: &[MappedSpan],
) -> Result<()> {
    let got = normalize(actual)?;
    let want = normalize(required.iter().copied())?;
    if got == want {
        Ok(())
    } else {
        Err(RegistryError::Gap)
    }
}

impl SpanMapping {
    pub fn covers(&self, point: PointRef) -> bool {
        self.coverage.iter().any(|mapped| {
            let span = mapped.span;
            if span.link() != point.link
                || span.track() != point.track
                || span.start().period() != point.s.period()
            {
                return false;
            }
            let x = point.s.offset();
            if point.s.period().is_some_and(|p| x >= p) {
                return false;
            }
            let (a, b) = (span.start().offset(), span.end().offset());
            #[cfg(feature = "mut-po-asset-6")]
            let before_end = {
                eprintln!("MUTANT_ACTIVATED: mut-po-asset-6 (closed right endpoint)");
                x <= b
            };
            #[cfg(not(feature = "mut-po-asset-6"))]
            let before_end = x < b;
            if a > b {
                x >= a || before_end
            } else {
                x >= a && before_end
            }
        })
    }
}

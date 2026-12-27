//! A report decision is separate from the inclusive limit on continuation.
use super::{
    Bindings, ClauseDeadline, DeadlineError, EmployeeDeadlines, StartDecision, bounds,
    inputs::Member, search,
};
use crate::{hos::*, project};

fn witnesses(
    m: &Member<'_>,
    r: &HosRegime,
    at: Tick,
    limit: &search::Limit,
) -> Result<Vec<ClauseDeadline>, DeadlineError> {
    let at = search::shifted(at, limit.delta)?;
    limit
        .clauses
        .iter()
        .map(|id| {
            let c = r
                .clauses
                .iter()
                .find(|c| c.id == *id)
                .ok_or(DeadlineError::Evidence(m.employee))?;
            Ok(ClauseDeadline {
                at,
                clause: *id,
                rows: c.rows.clone(),
                witness: m.witness.clone(),
            })
        })
        .collect()
}

pub(super) fn member(
    m: &Member<'_>,
    r: &HosRegime,
) -> Result<(EmployeeDeadlines, Bindings), DeadlineError> {
    let missing = bounds::missing(m, r);
    let (actual, before) = if missing.is_empty() {
        let before = (m.cut > 0)
            .then(|| m.project(r, &m.rows[..m.cut]))
            .transpose()?;
        (bounds::inspect(m, r, &m.rows, before.as_ref())?, before)
    } else {
        // Still validate the factual journal and regime when a missing
        // balance prevents us from computing a single certified deadline.
        project::try_project(&m.rows, r, &m.facts)?;
        let synthetic = matches!(r.scope, RegimeScope::Synthetic { .. })
            || matches!(m.history, Some(DutyHistory::DeclaredSynthetic { .. }));
        (
            bounds::Check {
                unsupported: missing,
                synthetic,
                ..bounds::Check::default()
            },
            None,
        )
    };
    let mut bindings = Bindings {
        employee: m.employee,
        operating: Vec::new(),
        final_release: Vec::new(),
        unsupported: actual.unsupported.iter().copied().collect(),
        synthetic: actual.synthetic,
    };
    let mut start = StartDecision::Permitted;
    if let Some(&id) = bindings.unsupported.first() {
        start = StartDecision::Refused {
            clause: id,
            earliest: None,
        };
    } else {
        if !actual.report_refused
            && let Some(limit) = search::find(m, r, before.as_ref(), &actual)?
        {
            if let Some(i) = m.operating {
                bindings.operating = witnesses(m, r, m.rows[i].to, &limit)?;
            }
            bindings.final_release = witnesses(m, r, m.rows[m.release].to, &limit)?;
        }
        if let Some((&id, _)) = actual.failed.first_key_value() {
            // Prefer the first binding limit on a rejected continuation.
            // The proposed tail can overrun another limit later on.
            let clause = bindings.final_release.first().map_or(id, |d| d.clause);
            let earliest = if actual.report_refused {
                actual
                    .failed
                    .values()
                    .copied()
                    .collect::<Option<Vec<_>>>()
                    .and_then(|times| times.into_iter().max())
            } else {
                None
            };
            start = StartDecision::Refused { clause, earliest };
        }
    }
    let margins = if bindings.unsupported.is_empty() {
        actual
            .margins
            .into_iter()
            .map(|(id, ms)| {
                let value = i64::try_from(ms).map_err(|_| DeadlineError::Clock)?;
                Ok((id, Tick::new(value)))
            })
            .collect::<Result<_, DeadlineError>>()?
    } else {
        Vec::new()
    };
    let result = EmployeeDeadlines {
        employee: m.employee,
        carrier: m.carrier(),
        start,
        operating: bindings.operating.first().cloned(),
        final_release: bindings.final_release.first().cloned(),
        margins,
    };
    #[cfg(all(test, feature = "mut-crew-phase-before-duty"))]
    let result = {
        let mut result = result;
        if m.at.phase < frr_core::key::Phase::Crew
            && let Some(stop) = &mut result.operating
            && stop.at == m.at.t
        {
            eprintln!("MUTANT_ACTIVATED: mut-crew-phase-before-duty");
            result.start = StartDecision::Permitted;
            stop.at = search::shifted(stop.at, 1)?;
        }
        result
    };
    Ok((result, bindings))
}

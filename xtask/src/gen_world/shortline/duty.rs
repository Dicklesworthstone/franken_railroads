//! Convert only the declared opening crew, then check the entire scheduled local.
use frr_core::{Digest, key::RailroadId, quantity::DurationMs, time::Tick};
use frr_crew::{
    hos::{
        ClauseId, DutyHistory, ScenarioVariantRef,
        synthetic::{
            self, ActivityKind, ActivityRecord, DutyProposal, HistoryBasis, HosRegime, StartKind,
        },
    },
    plan::synthetic::{advance_history, check_report_rest, deadline},
    project::DeclaredStart,
};
use frr_gen::generated::{
    GeneratedTables, Row,
    shortline::{CrewStart, OpeningDuty, ShortlineSetup},
};

/// A fresh start is a statement about this employee at this scenario's cut.
/// Never use unavailable, evidenced or missing history as a fresh start.
pub(super) fn declare(
    row: &Row<CrewStart>,
    carrier: RailroadId,
    scenario: ScenarioVariantRef,
) -> Result<(DeclaredStart, DutyHistory), String> {
    let OpeningDuty::DeclaredSynthetic = row.value.history;
    if row.value.through != Tick::ZERO {
        return Err("fresh duty history must start at the scenario epoch".into());
    }
    let start = DeclaredStart {
        employee: row.key,
        carrier,
        through: row.value.through,
        bounds: vec![(ClauseId(1), Tick::ZERO)],
    };
    let state = start
        .reference(scenario)
        .map_err(|e| format!("duty start: {e:?}"))?;
    Ok((start, DutyHistory::DeclaredSynthetic { state, scenario }))
}

pub(super) fn history(
    start: &DeclaredStart,
    evidence: &DutyHistory,
    regime: &HosRegime,
) -> Result<synthetic::DutyHistory, String> {
    let DutyHistory::DeclaredSynthetic { state, scenario } = evidence else {
        return Err("Shortline requires declared duty history".into());
    };
    if scenario.0 != regime.scenario
        || start.reference(*scenario).as_ref() != Ok(state)
        || start.through != Tick::ZERO
        || start.bounds != [(ClauseId(1), Tick::ZERO)]
    {
        return Err("inconsistent Shortline duty history".into());
    }
    Ok(synthetic::DutyHistory {
        employee: start.employee,
        basis: HistoryBasis::DeclaredRested {
            scenario: scenario.0,
        },
        from: start.through,
        through: start.through,
        records: vec![],
    })
}

pub(super) struct Roster {
    pub openings: Vec<DutyHistory>,
    pub local: synthetic::DutyHistory,
    pub regime: HosRegime,
}

pub(super) fn roster(
    t: &GeneratedTables,
    setup: &ShortlineSetup,
    resources: Digest,
) -> Result<Roster, String> {
    let [train] = t.schedules.as_slice() else {
        return Err("expected one scheduled Shortline local".into());
    };
    let carrier = t
        .legs
        .first()
        .ok_or("no carrier for Shortline crew")?
        .spec()
        .operating_carrier;
    let regime = HosRegime {
        scenario: resources,
        id: 1,
        version: 1,
        minimum_rest_ms: setup.tour.minimum_rest_ms,
        max_tour_duty_ms: setup.tour.max_tour_duty_ms,
        rolling: None,
    };
    if setup.crew.len() != t.employees.len() {
        return Err("missing or extra Shortline crew history".into());
    }
    let mut local = None;
    let mut openings = Vec::new();
    for employee in &t.employees {
        let row = setup
            .crew
            .iter()
            .find(|r| r.key == employee.key)
            .ok_or("no history for board employee")?;
        if row.value.board != employee.value.board
            || !t
                .boards
                .iter()
                .any(|r| r.key == row.value.board && r.value.contains(&row.key))
        {
            return Err("invalid employee board".into());
        }
        let (start, evidence) = declare(row, carrier, ScenarioVariantRef(resources))?;
        let mut prefix = history(&start, &evidence, &regime)?;
        check_report_rest(employee.key, &prefix, &regime)
            .map_err(|e| format!("opening rest: {e:?}"))?;
        if row.key == train.value.crew {
            let report = train.value.ready;
            if local.is_some() || employee.value.available_at > report || report < prefix.through {
                return Err("crew unavailable at report".into());
            }
            // The declared local is off duty until report. The yard job is separate.
            if report > prefix.through {
                let rest = ActivityRecord {
                    from: prefix.through,
                    to: report,
                    activity: ActivityKind::Rest,
                };
                advance_history(&mut prefix, &[rest])
                    .map_err(|e| format!("pre-report rest: {e:?}"))?;
            }
            local = Some(prefix);
        }
        openings.push(evidence);
    }
    Ok(Roster {
        openings,
        local: local.ok_or("no local crew history")?,
        regime,
    })
}

pub(super) fn proposal(
    t: &GeneratedTables,
    setup: &ShortlineSetup,
) -> Result<DutyProposal, String> {
    let [train] = t.schedules.as_slice() else {
        return Err("expected one Shortline assignment".into());
    };
    let schedule = &train.value;
    if t.legs.is_empty()
        || t.services.len() != t.legs.len()
        || !schedule
            .legs
            .iter()
            .copied()
            .eq(t.services.iter().map(|s| s.key))
    {
        return Err("incomplete local services".into());
    }
    let mut begin = schedule.ready;
    let mut suffix = Vec::new();
    for (service, leg) in t.services.iter().zip(&t.legs) {
        let spec = leg.spec();
        let window = spec.window;
        if spec.operating_carrier != t.legs[0].spec().operating_carrier
            || service.value.operating_leg != leg.digest()
            || service.value.train != train.key
            || service.value.window != window
            || window.start < begin
            || window.end <= window.start
        {
            return Err("invalid operating interval for duty".into());
        }
        if window.start > begin {
            suffix.push(ActivityRecord {
                from: begin,
                to: window.start,
                activity: ActivityKind::YardOrLocalWork,
            });
        }
        suffix.push(ActivityRecord {
            from: window.start,
            to: window.end,
            activity: ActivityKind::Operating,
        });
        begin = window.end;
    }
    let handover = setup
        .exchange
        .planned_confirmation(begin)
        .map_err(|_| "planned partner handover overflow")?;
    suffix.push(ActivityRecord {
        from: begin,
        to: handover,
        activity: ActivityKind::AdministrativeHandover,
    });
    begin = handover;
    let to = begin
        .checked_add(DurationMs::new(setup.tour.securement_ms))
        .map_err(|_| "local securement overflow")?;
    suffix.push(ActivityRecord {
        from: begin,
        to,
        activity: ActivityKind::Securement,
    });
    Ok(DutyProposal {
        start: StartKind::Report,
        suffix,
    })
}

impl Roster {
    pub(super) fn project(
        &self,
        proposal: &DutyProposal,
    ) -> Result<synthetic::EmployeeDeadlines, synthetic::DutyFault> {
        deadline(self.local.employee, &self.local, proposal, &self.regime)
    }
}

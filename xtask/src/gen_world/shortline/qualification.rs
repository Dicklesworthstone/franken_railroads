//! Dated delivery to the one-craft synthetic board and independent D5
//! locomotive allocation. Neither a board row nor an engine in inventory
//! authorizes the assignment by itself.
use super::duty::Roster;
use frr_core::{
    key::Phase,
    quantity::{DurationMs, Mm},
    rng::{QUANTILE_KNOTS, QuantizerId},
    service::{AssignmentId, EvidenceId},
    time::TickInterval,
};
use frr_crew::{
    hos::{
        self,
        synthetic::{ActivityKind as Planned, DutyProposal},
        *,
    },
    plan::StartDecision,
    roster::{self, QualificationView},
};
use frr_gen::{
    generated::{GeneratedTables, ShortlineCards, shortline::ShortlineSetup},
    performance::VehicleClass,
};
use frr_plan::power::{PowerAssignment, PowerDuty, PowerUnit};
use frr_plan_solve::power::assign_fifo;

#[cfg(test)]
mod tests;

pub(super) struct Dispatch {
    pub power: PowerAssignment,
    pub engine: PowerUnit,
    pub duty: PowerDuty,
    pub employee: EmployeeRef,
    pub through: Tick,
}

struct Call {
    delivered: DeliveredTimekeeping,
    request: CrewCallAction,
    qualifications: QualificationView,
    regime: hos::HosRegime,
}

fn interval(ms: u64) -> Result<Tick, String> {
    Ok(Tick::new(
        i64::try_from(ms).map_err(|_| "assignment duration overflow")?,
    ))
}

fn call(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    crew: &Roster,
    job: &DutyProposal,
) -> Result<Call, String> {
    let a = s.assignment;
    let [train] = t.schedules.as_slice() else {
        return Err("one Shortline train required".into());
    };
    let employee = train.value.crew;
    let carrier = a.carrier;
    let report = job.suffix.first().ok_or("empty Shortline tour")?.from;
    let delivered = Tick::new(
        report
            .get()
            .checked_sub(a.call_lead_ms)
            .ok_or("call lead overflow")?,
    );
    let [opening] = crew.openings.as_slice() else {
        return Err("expected one named opening history".into());
    };
    let [row] = s.crew.as_slice() else {
        return Err("expected one named crew row".into());
    };
    let (declared, expected) =
        super::duty::declare(row, carrier, ScenarioVariantRef(crew.regime.scenario))?;
    if employee != row.key
        || employee != crew.local.employee
        || opening != &expected
        || super::duty::history(&declared, opening, &crew.regime)?.basis != crew.local.basis
        || report < crew.local.through
        || delivered < Tick::ZERO
        || t.legs.is_empty()
        || t.legs
            .iter()
            .any(|leg| leg.spec().operating_carrier != carrier)
        || !t.employees.iter().any(|p| {
            p.key == employee
                && p.value.board == row.value.board
                && p.value.available_at <= delivered
        })
        || !t
            .boards
            .iter()
            .any(|b| b.key == row.value.board && b.value.contains(&employee))
    {
        return Err("missing, late or foreign local crew".into());
    }
    let assignment = AssignmentRef {
        id: AssignmentId::new(1),
        version: 1,
    };
    let request = CrewCallAction {
        job: assignment,
        employees: [employee].into_iter().collect(),
        on_duty_at: report,
        relief_of: None,
    };
    let jurisdiction = Jurisdiction::Us;
    let home = TerminalId(s.yard().spec.id.get());
    let role = CraftSet::ENGINEER;
    let train = train.key;
    let id = JobId(u64::from(assignment.id.get()));
    let rest = |from, to| ActivityRecord {
        employee,
        carrier,
        jurisdiction,
        location: LocRef::Terminal(home),
        tour: TourId(0),
        job: None,
        release: None,
        cause: None,
        from,
        to,
        activity: ActivityKind::Rest {
            at: home,
            accommodation: true,
        },
    };
    // Both parts are explicit: declared off-duty time through delivery,
    // then the proposed uninterrupted remainder until reporting.
    let reported = vec![rest(Tick::new(-a.prior_rest_ms), delivered)];
    let mut proposed = vec![rest(delivered, report)];
    for (index, part) in job.suffix.iter().enumerate() {
        let activity = match part.activity {
            Planned::Operating => ActivityKind::Operating { train },
            Planned::YardOrLocalWork => ActivityKind::YardOrLocalWork { job: id },
            Planned::OtherMandatoryService => ActivityKind::OtherMandatoryService {
                cause: CauseRef(s.card),
            },
            Planned::AdministrativeHandover => ActivityKind::AdministrativeHandover,
            Planned::Securement => ActivityKind::Securement { train },
            _ => return Err("unexpected Shortline call activity".into()),
        };
        proposed.push(ActivityRecord {
            employee,
            carrier,
            jurisdiction,
            location: LocRef::OnLine(a.territory),
            tour: TourId(1),
            job: Some(id),
            activity,
            from: part.from,
            to: part.to,
            cause: None,
            release: (index + 1 == job.suffix.len()).then_some(ReleaseKind::Final),
        });
    }
    // The card names a fixed lead rather than a stochastic availability
    // model. D5 consumes a quantile table even for a point mass.
    let knots = vec![a.call_lead_ms; QUANTILE_KNOTS].into_boxed_slice();
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let pin = IntQuantileTable::content_digest(&knots, law).map_err(|_| "bad call lead")?;
    let lead = IntQuantileTable::new(knots, law, pin).map_err(|_| "unbound call lead")?;
    let kind = CertKind::Engineer49Cfr240;
    let report_key = EventKey {
        t: report,
        phase: Phase::Crew,
        round: 0,
        target: train,
        origin: employee,
        oseq: 1,
    };
    let duty = DeliveredCall {
        job: assignment,
        relief_of: None,
        report: report_key,
        delivered_at: delivered,
        rule: CallRule {
            lead,
            rest_option: Some(interval(s.tour.minimum_rest_ms)?),
            deadhead: DeadheadRule::OnTrain,
            quiet: QuietRef(s.card),
        },
        lead_draw: 0,
        size: CrewSizeRule {
            min: 1,
            exceptions: vec![],
        },
        required: role,
        roles: vec![(employee, role)],
        jurisdictions: vec![jurisdiction],
        segments: vec![a.territory],
        certificates: vec![CertificationRule {
            jurisdiction,
            craft: role,
            kind,
            instrument: a.credential_row,
            former: None,
        }],
        calendar: CallCalendar {
            epoch: s.epoch,
            local: s.calendar.operating.clone(),
            rules: s.calendar.rules.clone(),
        },
        recognition: vec![],
        mark_off: vec![],
        reserved: vec![],
        protected: vec![],
        permissions: vec![],
        proposed,
        // No monthly balances in this max-consecutive scenario. The opening
        // declaration above and the dated rest journal are both required.
        history: vec![],
    };
    let delivered = DeliveredTimekeeping {
        recipient: PrincipalId::new(1),
        as_of: delivered,
        reported,
        contacts: vec![],
        calls: vec![duty],
    };
    let issued = Tick::new(a.credential_from_ms);
    let qualifications = QualificationView {
        as_of: delivered.as_of,
        certs: vec![(
            employee,
            Certification {
                kind,
                jurisdiction,
                issued,
                instrument: a.credential_row,
                valid: (issued, Tick::new(a.credential_until_ms)),
                carried_forward: false,
                evidence: EvidenceRef {
                    id: EvidenceId::new(a.credential_evidence),
                    version: 1,
                },
            },
        )],
        last: vec![],
        territory: vec![(employee, a.territory, Tick::new(a.territory_until_ms))],
    };
    let regime = hos::HosRegime {
        id: RegimeId("shortline-engineer".into()),
        version: 1,
        scope: RegimeScope::Synthetic {
            shaped_on: Some(jurisdiction),
            variant: ScenarioVariantRef(crew.regime.scenario),
        },
        clauses: vec![HosClause {
            id: ClauseId(1),
            rule: HosRule::MaxConsecutiveOnDuty {
                limit: interval(crew.regime.max_tour_duty_ms)?,
            },
            rows: vec![a.duty_row],
            status: RuleStatus::Hypothesis,
        }],
        calendar: CalendarRule::default(),
    };
    Ok(Call {
        delivered,
        request,
        qualifications,
        regime,
    })
}

impl Call {
    fn check(&self) -> Result<hos::EmployeeRef, String> {
        let result = roster::eligible(
            &self.delivered,
            &self.request,
            &self.qualifications,
            std::slice::from_ref(&self.regime),
            &[],
            &Variants::default(),
        )
        .map_err(|e| format!("Shortline qualified call: {e:?}"))?;
        let [row] = result.per_employee.as_slice() else {
            return Err("incomplete engineer qualification".into());
        };
        if row.start != StartDecision::Permitted
            || self.request.employees.as_slice() != [row.employee]
            || row.final_release.is_none()
            || row.operating.is_none()
        {
            return Err("missing engineer duty bounds".into());
        }
        Ok(row.employee)
    }
}

fn power(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    job: &DutyProposal,
) -> Result<(PowerUnit, PowerDuty), String> {
    let a = s.assignment;
    let engine = t
        .vehicles
        .first()
        .filter(|r| {
            r.value.locomotive
                && r.key == s.local.road_engine
                && r.value.initial_resource == s.lead.resource
                && r.value.length_mm == s.local.engine_mm
        })
        .ok_or("missing scheduled locomotive")?;
    let cards = ShortlineCards::load().map_err(|e| e.to_string())?;
    if cards.digest() != s.card {
        return Err("foreign locomotive terms".into());
    }
    let (performance, _) = cards.into_parts();
    let power = PowerUnit {
        locomotive: engine.key,
        carrier: a.carrier,
        at: t.network.yard,
        available_at: Tick::new(a.engine_ready_ms),
        serviceable: a.engine_serviceable,
        mass: performance.vehicle_mass_kg(VehicleClass::Locomotive),
        length: Mm::new(engine.value.length_mm),
    };
    let start = job.suffix.first().ok_or("empty power duty")?.from;
    let through = job.suffix.last().ok_or("missing locomotive release")?.to;
    let duty = PowerDuty {
        train: s.lead.train,
        carrier: a.carrier,
        from: t.network.yard,
        to: t.network.interchange,
        occupied: TickInterval {
            start,
            end: through,
        },
        locomotives: 1,
        powered: 1,
        turnaround: DurationMs::new(a.turnaround_ms),
    };
    Ok((power, duty))
}

fn allocate(
    s: &ShortlineSetup,
    power: PowerUnit,
    duty: PowerDuty,
) -> Result<PowerAssignment, String> {
    let mut result =
        assign_fifo(&[power], &[duty]).map_err(|e| format!("Shortline power assignment: {e:?}"))?;
    let power = result
        .assignments
        .pop()
        .ok_or("Shortline power shortfall")?;
    if !result.shortfalls.is_empty()
        || !result.assignments.is_empty()
        || power.train != s.lead.train
        || power.units.len() != 1
        || power.units[0].locomotive != s.local.road_engine
        || !power.units[0].powered
    {
        return Err("unusable Shortline power allocation".into());
    }
    Ok(power)
}

pub(super) fn assign(
    t: &GeneratedTables,
    s: &ShortlineSetup,
    crew: &Roster,
    job: &DutyProposal,
) -> Result<Dispatch, String> {
    let employee = call(t, s, crew, job)?.check()?;
    let (unit, duty) = power(t, s, job)?;
    let power = allocate(s, unit, duty)?;
    Ok(Dispatch {
        power,
        engine: unit,
        duty,
        employee,
        through: duty.occupied.end,
    })
}

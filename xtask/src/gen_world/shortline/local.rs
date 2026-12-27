//! Pay one recorded duty per branch. A C4 exercise and the commercial tour
//! are alternative executions of the same assignment, never two paychecks.
use super::duty::Roster;
use frr_core::{
    key::{EventKey, Phase},
    quantity::DurationMs,
    time::Tick,
};
use frr_crew::{
    hos::synthetic::{ActivityKind, ActivityRecord, DutyProposal, StartKind},
    verify,
};
use frr_gen::generated::shortline::{
    ShortlineSetup,
    local::{CompletedWork, DeliveryRun, ExchangeReceipt},
};
use frr_ledger::crew::{
    self, ActivityRate, ActualActivity, ActualDuty, CrewPayRate, CrewPricing, PayRounding,
};

pub(super) struct Labour {
    pub moves: u16,
    pub tour_ms: u64,
    pub pricing: CrewPricing,
}

#[derive(Default)]
struct Journal {
    rows: Vec<ActivityRecord>,
    moves: u16,
}

impl Journal {
    fn interval(&mut self, from: Tick, to: Tick, activity: ActivityKind) -> Result<(), String> {
        if to <= from || self.rows.last().is_some_and(|r| r.to != from) {
            return Err("gap, overlap or empty interval in local duty".into());
        }
        self.rows.push(ActivityRecord { from, to, activity });
        Ok(())
    }

    fn standby(&mut self, from: Tick, to: Tick) -> Result<(), String> {
        if from != to {
            self.interval(from, to, ActivityKind::OtherMandatoryService)?;
        }
        Ok(())
    }

    fn switch(&mut self, trip: &CompletedWork) -> Result<(), String> {
        let from = trip.departed.t;
        let to = trip.returned.t;
        let elapsed = to.checked_sub(from).map_err(|_| "invalid switch clock")?;
        if trip.work.moves == 0
            || trip.work.crew_ms != [(1, Tick::new(elapsed))]
            || trip.actions.is_empty()
            || trip
                .actions
                .iter()
                .any(|(key, _)| *key <= trip.departed || *key >= trip.returned)
        {
            return Err("switching work differs from released local job".into());
        }
        self.moves = self
            .moves
            .checked_add(trip.work.moves)
            .ok_or("switch count overflow")?;
        self.interval(from, to, ActivityKind::YardOrLocalWork)
    }

    fn price(self, roster: &Roster, setup: &ShortlineSetup, until: Tick) -> Result<Labour, String> {
        let employee = roster.local.employee;
        let opening = setup
            .crew
            .iter()
            .find(|row| row.key == employee)
            .ok_or("missing Shortline employee pay terms")?;
        let train = setup.lead.train;
        let from = roster.local.through;
        if self.rows.first().is_none_or(|r| r.from != from) {
            return Err("local duty does not start at report".into());
        }
        let to = self.rows.last().ok_or("missing release")?.to;
        let proposal = DutyProposal {
            start: StartKind::Report,
            suffix: self.rows,
        };
        let projection = roster
            .project(&proposal)
            .map_err(|e| format!("local duty deadline: {e:?}"))?;
        let record = verify::ActualDuty {
            start: StartKind::Report,
            closed: proposal.suffix,
            open: None,
            through: to,
        };
        let audit = verify::verify(employee, &roster.local, &record, &roster.regime)
            .map_err(|e| format!("local duty verification: {e:?}"))?;
        if audit.start.is_err()
            || audit.has_violation()
            || !audit.incomplete_history.is_empty()
            || projection.tour_duty_ms != from.get().abs_diff(to.get())
        {
            return Err("unverified local duty".into());
        }
        // Each boundary closes the preceding interval and opens the next.
        let reported = EventKey {
            t: from,
            phase: Phase::Crew,
            round: 0,
            target: train,
            origin: employee,
            oseq: 1,
        };
        let mut boundary = reported;
        let mut activities = Vec::new();
        for row in record.closed {
            let name = match row.activity {
                ActivityKind::Operating => "operating",
                ActivityKind::YardOrLocalWork => "switching",
                ActivityKind::OtherMandatoryService => "standby",
                ActivityKind::AdministrativeHandover => "handover",
                ActivityKind::Securement => "securement",
                _ => return Err("unpriced duty classification".into()),
            };
            let end = EventKey {
                t: row.to,
                oseq: boundary
                    .oseq
                    .checked_add(1)
                    .ok_or("crew journal overflow")?,
                ..boundary
            };
            activities.push(ActualActivity {
                activity: name.into(),
                from: row.from,
                to: row.to,
                opened_by: boundary,
                closed_by: end,
            });
            boundary = end;
        }
        let duty = ActualDuty {
            employee,
            train,
            assignment: 1,
            assignment_version: 1,
            reported_by: reported,
            released_by: Some(boundary),
            activities,
        };
        let rate = CrewPayRate {
            id: format!("shortline-duty-{}", setup.card),
            version: 1,
            employee,
            start_cents: 0,
            rounding: PayRounding::HalfEven,
            activities: [
                ("switching", opening.value.switching_cents_per_hour),
                ("operating", setup.tour.operating_cents_per_hour),
                ("standby", setup.tour.standby_cents_per_hour),
                ("handover", setup.tour.standby_cents_per_hour),
                ("securement", setup.tour.securement_cents_per_hour),
            ]
            .into_iter()
            .map(|(name, rate)| ActivityRate {
                activity: name.into(),
                cents_per_hour: rate,
            })
            .collect(),
        };
        let pricing = crew::price_crew(&[duty], &[rate], until)
            .map_err(|e| format!("Shortline crew price: {e:?}"))?;
        if !pricing.gaps.is_empty() {
            return Err("unpriced local activity".into());
        }
        Ok(Labour {
            moves: self.moves,
            tour_ms: projection.tour_duty_ms,
            pricing,
        })
    }
}

pub(super) fn switching(
    roster: &Roster,
    setup: &ShortlineSetup,
    trip: &CompletedWork,
    until: Tick,
) -> Result<Labour, String> {
    let mut journal = Journal::default();
    journal.switch(trip)?;
    journal.price(roster, setup, until)
}

/// The operating windows of this synthetic script end at witnessed arrivals.
/// Attribute only actual local work to switching. Waiting for release or the
/// next departure is still on duty. The partner's fee is separate.
pub(super) fn tour(
    roster: &Roster,
    setup: &ShortlineSetup,
    job: &DutyProposal,
    run: &DeliveryRun,
    handoff: &ExchangeReceipt,
) -> Result<Labour, String> {
    let mut journal = Journal::default();
    let mut stops = run.trips.iter().peekable();
    let mut secured = false;
    let mut confirmed = None;
    for row in &job.suffix {
        match row.activity {
            ActivityKind::Operating if !secured => {
                journal.interval(row.from, row.to, row.activity)?
            }
            ActivityKind::YardOrLocalWork if !secured => {
                let spot = stops.next().ok_or("no delivered car for local dwell")?;
                if spot.departed.t != row.from {
                    return Err("spot time differs from service arrival".into());
                }
                journal.switch(spot)?;
                let mut at = spot.returned.t;
                if stops.peek().is_none() {
                    journal.standby(at, handoff.pickup.departed.t)?;
                    journal.switch(&handoff.pickup)?;
                    at = handoff.pickup.returned.t;
                }
                journal.standby(at, row.to)?;
            }
            ActivityKind::AdministrativeHandover
                if confirmed.is_none()
                    && row.from == handoff.offered.t
                    && row.to <= handoff.confirmed.t
                    && handoff.confirmed.t <= handoff.cutoff =>
            {
                journal.interval(
                    row.from,
                    handoff.confirmed.t,
                    ActivityKind::AdministrativeHandover,
                )?;
                confirmed = Some(row.to);
            }
            ActivityKind::Securement
                if !secured
                    && confirmed == Some(row.from)
                    && row.from.get().abs_diff(row.to.get()) == setup.tour.securement_ms =>
            {
                // A late confirmation cannot consume the securement allowance.
                let release = handoff
                    .confirmed
                    .t
                    .checked_add(DurationMs::new(setup.tour.securement_ms))
                    .map_err(|_| "securement time overflow")?;
                journal.interval(handoff.confirmed.t, release, ActivityKind::Securement)?;
                secured = true;
            }
            _ => return Err("unexpected activity in scheduled local".into()),
        }
    }
    if stops.next().is_some() || !secured {
        return Err("incomplete local journal".into());
    }
    journal.price(roster, setup, Tick::new(setup.settlement.closes_ms[0]))
}

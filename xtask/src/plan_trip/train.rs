//! Materialize all admitted block moves of a train from one dated stop roster.
use super::{Calendar, DAY, Service, WEEK};
use frr_core::{
    key::{BlockId, RailroadId, YardId},
    service::{ServiceDate, ServiceDays, ServiceRun, ServiceSymbol, WeekTime},
    time::{Tick, TickInterval},
};
use frr_plan::{
    check::{
        connections::{
            AmbiguityRule, DatedChange, DatedStop, PickupStop, RunCalendar, WeeklyService,
            expand_changed_runs, expand_pickups,
        },
        itinerary::CarryingLeg,
    },
    schema::PlanVersionRef,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Train {
    pub name: String,
    pub symbol: u32,
    pub section: u8,
    pub carrier: u32,
    pub stops: Vec<Call>,
    pub blocks: Vec<Block>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Call {
    pub yard: u32,
    pub arrive_ms: i64,
    pub depart_ms: i64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Block {
    pub name: String,
    pub block: u32,
    pub board_at_stop: u16,
    pub set_out_at_stop: u16,
    pub cutoff_ms: i64,
}

impl From<&Service> for Train {
    fn from(s: &Service) -> Self {
        Self {
            name: s.name.clone(),
            symbol: s.symbol,
            section: s.section,
            carrier: s.carrier,
            stops: vec![
                Call {
                    yard: s.from,
                    arrive_ms: s.depart_ms,
                    depart_ms: s.depart_ms,
                },
                Call {
                    yard: s.to,
                    arrive_ms: s.arrive_ms,
                    depart_ms: s.arrive_ms,
                },
            ],
            blocks: vec![Block {
                name: s.name.clone(),
                block: s.block,
                board_at_stop: 0,
                set_out_at_stop: 1,
                cutoff_ms: s.cutoff_ms,
            }],
        }
    }
}

impl Train {
    fn pattern(&self) -> Result<Vec<PickupStop>, String> {
        if self.stops.len() < 2
            || self.stops.len() > usize::from(u16::MAX) + 1
            || self.blocks.is_empty()
        {
            return Err("a train needs 2–65,536 calls and at least one carrying block".into());
        }
        if self.stops.iter().any(|s| s.arrive_ms > s.depart_ms)
            || self
                .stops
                .windows(2)
                .any(|s| s[0].depart_ms > s[1].arrive_ms)
        {
            return Err("expected preceding departure <= arrival <= departure at each stop".into());
        }
        let mut pickups = vec![BTreeMap::new(); self.stops.len()];
        let mut moves = BTreeSet::new();
        for block in &self.blocks {
            let at = usize::from(block.board_at_stop);
            if block.board_at_stop >= block.set_out_at_stop
                || usize::from(block.set_out_at_stop) >= self.stops.len()
            {
                return Err(format!("invalid boarding/set-out stops for {}", block.name));
            }
            if !moves.insert((block.board_at_stop, block.block, block.set_out_at_stop)) {
                return Err(format!("duplicate carrying movement for {}", block.name));
            }
            if block.cutoff_ms > self.stops[at].depart_ms {
                return Err(format!("cutoff after departure for {}", block.name));
            }
            let prev = pickups[at].insert(BlockId::new_checked(block.block), block.cutoff_ms);
            if prev.is_some_and(|p| p != block.cutoff_ms) {
                return Err(format!(
                    "conflicting cutoffs for block {} at stop {at}",
                    block.block
                ));
            }
        }
        let label =
            |ms: i64| WeekTime::new(ms.rem_euclid(WEEK) as u32).expect("reduced modulo one week");
        Ok(self
            .stops
            .iter()
            .zip(pickups)
            .map(|(s, cutoffs)| PickupStop {
                departure: label(s.depart_ms),
                pickups: cutoffs.keys().copied().collect(),
                cutoffs: cutoffs.into_iter().map(|(b, t)| (b, label(t))).collect(),
            })
            .collect())
    }

    pub fn occurrences(
        &self,
        plan: PlanVersionRef,
        calendar: &Calendar,
        weekly: Option<(ServiceDays, TickInterval, Vec<DatedChange>)>,
    ) -> Result<(ServiceDate, Vec<Vec<DatedStop>>), String> {
        let pattern = self.pattern()?;
        let day = i32::try_from(self.stops[0].depart_ms.div_euclid(DAY))
            .map_err(|_| "service date out of range")?;
        let run = ServiceRun {
            plan: plan.plan,
            version: plan.version,
            service: ServiceSymbol::new(self.symbol),
            date: ServiceDate::new(day),
            section: self.section,
        };
        let anchor = expand_pickups(
            run,
            &pattern,
            calendar.origin,
            calendar.epoch,
            &calendar.rules,
            &calendar.calendar,
            AmbiguityRule::Refuse,
        )
        .map_err(|e| format!("dated boarding timetable: {e:?}"))?;
        if anchor
            .iter()
            .zip(&self.stops)
            .any(|(a, s)| a.departure().get() != s.depart_ms)
            || self.blocks.iter().any(|b| {
                anchor[usize::from(b.board_at_stop)].cutoff(BlockId::new_checked(b.block))
                    != Some(Tick::new(b.cutoff_ms))
            })
        {
            return Err("dated expansion does not reproduce the supplied times".into());
        }
        let Some((days, horizon, changes)) = weekly else {
            return Ok((run.date, vec![anchor]));
        };
        let template = WeeklyService {
            symbol: run.service,
            section: run.section,
            days,
            stops: pattern,
            local_time_rule: AmbiguityRule::Refuse,
            contingencies: None,
        };
        let pin = RunCalendar {
            service_date_origin: calendar.origin,
            epoch: calendar.epoch,
            rules: &calendar.rules,
            calendar: &calendar.calendar,
        };
        let runs = expand_changed_runs(&[template], &changes, plan, horizon, &pin)
            .map_err(|e| format!("weekly occurrence: {e:?}"))?;
        Ok((run.date, runs.into_iter().map(|r| r.stops).collect()))
    }

    pub fn carrying_leg(
        &self,
        plan: PlanVersionRef,
        stops: &[DatedStop],
        block: &Block,
    ) -> Result<CarryingLeg, String> {
        let board = usize::from(block.board_at_stop);
        let end = usize::from(block.set_out_at_stop);
        let call = &self.stops[end];
        let dwell = i128::from(call.depart_ms) - i128::from(call.arrive_ms);
        let arrival = i64::try_from(i128::from(stops[end].departure().get()) - dwell)
            .map_err(|_| "arrival out of range")?;
        Ok(CarryingLeg {
            plan,
            board: stops[board].clone(),
            set_out: stops[end].clone(),
            from: YardId::new(self.stops[board].yard),
            to: YardId::new(call.yard),
            carrier: RailroadId::new_checked(self.carrier),
            block: BlockId::new_checked(block.block),
            arrival: Tick::new(arrival),
        })
    }
}

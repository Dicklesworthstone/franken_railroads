//! Meter committed head traversals. The movement kernel owns the stock,
//! fractional carry and refusal boundary. This adapter never forecasts burn.
use super::{freight::Admission, key};
use crate::run_freight::{bind_replay_fuel, fuel_quantities};
use frr_core::{ContentHash, key::YardId};
use frr_kernel::movement::{
    MovementReplay, MovementReport, MovementScript,
    connection::YardAnchorBinding,
    fuel::{FUEL_DENOMINATOR, FuelEvent, FuelEventKind, FuelPlan, FuelState},
};
use frr_plan::power::PowerPlan;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) fn bind(
    bytes: &[u8],
    script: &MovementScript,
    power: Option<&PowerPlan>,
    freight: Option<&Admission>,
) -> Result<(FuelPlan, Meter), String> {
    let power = power.ok_or("--fuel requires --power")?;
    let [east, west] = freight.ok_or("--fuel requires --freight")?.notches;
    let mut notches = BTreeMap::new();
    let mut yards = Vec::new();
    // The power loader checked that the two duties connect opposite
    // terminals. Use their actual origins, even when the meet retimes one.
    for (yard, train, notch) in [(1, key(2, 1)?, east), (2, key(2, 2)?, west)] {
        let duty = power
            .duties
            .iter()
            .find(|duty| duty.train == train)
            .ok_or("fuel needs both named power duties")?;
        yards.push(YardAnchorBinding {
            yard: YardId::new(yard),
            anchor: duty.from,
        });
        notches.insert(train, notch);
    }
    let plan = bind_replay_fuel(bytes, script, &yards, power, notches)?;
    let meter = Meter {
        card: ContentHash::hash(bytes),
        initial_tanks: plan
            .tanks
            .iter()
            .map(|row| u128::from(row.opening_ml))
            .sum(),
        initial_pads: plan.pads.iter().map(|row| u128::from(row.opening_ml)).sum(),
        seen: 0,
        acquired: 0,
        refuelled: 0,
        consumed: 0,
        rate_time: 0,
    };
    Ok((plan, meter))
}

/// Constant storage between slices. Restoration recreates the journal, so a
/// new meter can fold its entire prefix once, including any fractional carry.
pub(crate) struct Meter {
    card: ContentHash,
    initial_tanks: u128,
    initial_pads: u128,
    seen: usize,
    acquired: u128,
    refuelled: u128,
    consumed: u128,
    rate_time: u128,
}

impl Meter {
    fn summarize(&mut self, events: &[FuelEvent], stock: &FuelState) -> Result<Value, String> {
        let fresh = events
            .get(self.seen..)
            .ok_or("fuel journal lost a committed event")?;
        for event in fresh {
            // Counts and mL are bounded by usize and u64. Widen before
            // summing. The time x rate cross-check needs an extra factor.
            match &event.kind {
                FuelEventKind::Acquired { millilitres, .. } => {
                    self.acquired += u128::from(*millilitres)
                }
                FuelEventKind::Refuelled { millilitres, .. } => {
                    self.refuelled += u128::from(*millilitres)
                }
                FuelEventKind::Consumed {
                    millilitres,
                    interval,
                    ml_per_hour,
                    ..
                } => {
                    self.consumed += u128::from(*millilitres);
                    let ms = interval.end.get().abs_diff(interval.start.get());
                    self.rate_time = self
                        .rate_time
                        .checked_add(u128::from(ms) * u128::from(*ml_per_hour))
                        .ok_or("fuel interval total overflow")?;
                }
            }
        }
        self.seen = events.len();
        let tanks: u128 = stock
            .tanks
            .iter()
            .map(|row| u128::from(row.millilitres))
            .sum();
        let pads: u128 = stock
            .pads
            .iter()
            .map(|row| u128::from(row.millilitres))
            .sum();
        let residue: u128 = stock
            .tanks
            .iter()
            .map(|row| u128::from(row.remainder))
            .sum();
        if self
            .initial_tanks
            .checked_add(self.refuelled)
            .and_then(|v| v.checked_sub(self.consumed))
            != Some(tanks)
            || self
                .initial_pads
                .checked_add(self.acquired)
                .and_then(|v| v.checked_sub(self.refuelled))
                != Some(pads)
            || self
                .consumed
                .checked_mul(u128::from(FUEL_DENOMINATOR))
                .and_then(|v| v.checked_add(residue))
                != Some(self.rate_time)
        {
            return Err("fuel journal disagrees with committed stock or fractional carry".into());
        }
        Ok(json!({
            "card_digest": self.card, "event_count": self.seen,
            "last_commit": events.last().map(|row| row.committed_by),
            "acquired_ml": self.acquired.to_string(), "refuelled_ml": self.refuelled.to_string(),
            "consumed_ml": self.consumed.to_string(), "tank_ml": tanks.to_string(), "pad_ml": pads.to_string(),
            "sum_remainders": residue.to_string(), "denominator": FUEL_DENOMINATOR,
        }))
    }

    fn stock(replay: &MovementReplay) -> Result<FuelState, String> {
        replay
            .fuel_state()
            .map_err(|error| error.to_string())?
            .ok_or_else(|| "fuel-enabled replay lost its stock".into())
    }

    pub(crate) fn snapshot(&mut self, replay: &MovementReplay) -> Result<Value, String> {
        self.summarize(replay.fuel_events(), &Self::stock(replay)?)
    }

    pub(super) fn report(
        mut self,
        replay: &MovementReplay,
        result: &MovementReport,
    ) -> Result<Value, String> {
        let stock = Self::stock(replay)?;
        let events = replay.fuel_events();
        let summary = self.summarize(events, &stock)?;
        let mut report = fuel_quantities(events, &stock);
        report["movement_scope"] = json!("generated_two_train_meet");
        report["unmodeled_activity"] = json!(["idling", "yard_work"]);
        report["frontier"] = json!(result.frontier);
        report["pending"] = json!(result.pending != 0);
        report["summary"] = summary;
        Ok(report)
    }
}

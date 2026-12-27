//! Synthetic opening history for the loaded local. Booking and loading
//! precede tick zero. No future delivery or settlement is inferred here.
use super::{WorldError, invalid};
use frr_core::time::{Tick, TickInterval};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intake {
    pub car_type: u32,
    pub contract_sites: Vec<u32>,
    pub booked_tariff_cents: u32,
    pub booked_contract_cents: u32,
    pub slot_ms: u32,
    pub spot_ms: u32,
    pub load_ms: u32,
    pub max_consist_kg: u64,
    pub max_consist_mm: u64,
    pub max_cars: u32,
}

impl Intake {
    pub(super) fn validate(&self, customers: u32) -> Result<(), WorldError> {
        if self.car_type == 0
            || self.slot_ms < 4
            || self.spot_ms == 0
            || self.load_ms == 0
            || self
                .spot_ms
                .checked_add(self.load_ms)
                .is_none_or(|ms| ms >= self.slot_ms)
            || self.booked_tariff_cents == 0
            || self.booked_contract_cents == 0
            || self.contract_sites.is_empty()
            || self.contract_sites.len() >= customers as usize
            || self.contract_sites.windows(2).any(|p| p[0] >= p[1])
            || self
                .contract_sites
                .iter()
                .any(|&i| !(1..=customers).contains(&i))
            || self.max_consist_mm == 0
            || self.max_consist_kg == 0
            || self.max_cars == 0
        {
            return Err(invalid(
                "incomplete or ambiguous Shortline car supply terms",
            ));
        }
        Ok(())
    }

    pub fn contract(&self, ordinal: u32) -> bool {
        self.contract_sites.binary_search(&ordinal).is_ok()
    }

    pub fn booked_cents(&self, ordinal: u32) -> u32 {
        if self.contract(ordinal) {
            self.booked_contract_cents
        } else {
            self.booked_tariff_cents
        }
    }

    /// Slot zero is commercial intake. The last appointment ends at the
    /// opening. All appointment windows are half open.
    pub fn slot(&self, ordinal: u32, customers: u32) -> Result<TickInterval, WorldError> {
        let remaining = customers
            .checked_sub(ordinal)
            .ok_or_else(|| invalid("unknown appointment"))?;
        let width = i64::from(self.slot_ms);
        let end = i64::from(remaining)
            .checked_mul(-width)
            .ok_or_else(|| invalid("appointment end overflow"))?;
        let start = end
            .checked_sub(width)
            .ok_or_else(|| invalid("appointment start overflow"))?;
        Ok(TickInterval {
            start: Tick::new(start),
            end: Tick::new(end),
        })
    }
}

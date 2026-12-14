//! Synthetic USD charges for explicitly contracted terminal handling.
//!
//! A handling observation is a statistic until an authored contract names its
//! yard, payer and supplier. No yard ownership, labor rate, fuel consumption or
//! payment is inferred. These terms describe a separate purchased service; the
//! caller must not use them to pay the same work twice through crew payroll.
//!
//! The caller authenticates committed arrival and terminal events. Only a
//! completed job earns a payable; queue time and an unfinished job's forecast
//! duration are never priced. This instrument is separate from maintenance
//! work pricing, which consumes maintenance work attempts and completions.

use crate::crew::PayRounding;
use frr_core::{
    key::{EntityKey, EventKey, Phase, RailroadId, YardId},
    time::Tick,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write;

/// One observed start and, if committed, its completion. For unfinished work,
/// `work_ms` is zero: a planned duration is not an actual priced quantity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActualHandling {
    pub car: EntityKey,
    pub train: EntityKey,
    pub yard: YardId,
    pub server: u16,
    pub arrival: EventKey,
    pub started: EventKey,
    pub completed: Option<EventKey>,
    pub work_ms: u64,
}

/// Exactly one pinned contract per yard. An identity/version pins the complete
/// scope and terms below; a different yard needs its own contract identity.
/// Both rates may be explicitly zero. Absence of a contract is statistic-only,
/// not a missing-rate payable or an inferred free-service agreement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminalHandlingContract {
    pub yard: YardId,
    pub payer: RailroadId,
    pub payee: String,
    pub id: String,
    pub version: u32,
    pub per_job_cents: u64,
    pub cents_per_hour: u64,
    pub rounding: PayRounding,
}

/// The physical occurrence, independent of contract terms and observation
/// horizon. A later visit by the same car remains a distinct occurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct TerminalHandlingId {
    pub yard: YardId,
    pub arrival: EventKey,
    pub car: EntityKey,
    pub train: EntityKey,
}

impl ActualHandling {
    pub fn id(&self) -> TerminalHandlingId {
        TerminalHandlingId {
            yard: self.yard,
            arrival: self.arrival,
            car: self.car,
            train: self.train,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TerminalHandlingCharge {
    pub handling: TerminalHandlingId,
    pub contract_id: String,
    pub contract_version: u32,
    pub payer: RailroadId,
    pub payee: String,
    /// "job" or "work"; hourly rounding occurs once per complete job.
    pub kind: String,
    /// Zero for the fixed job component, actual work milliseconds otherwise.
    pub quantity_ms: u64,
    /// Positive payable magnitude. Management recognition uses its negative.
    pub cents: i64,
    pub earned_at: Tick,
    pub earned_by: EventKey,
    /// Includes the complete arrival key and physical identities, not a rate
    /// version, a report position, or a predicted completion date.
    pub leg: String,
    pub source: ActualHandling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalHandlingGapReason {
    Overflow,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TerminalHandlingPricingGap {
    pub handling: TerminalHandlingId,
    pub kind: String,
    pub reason: TerminalHandlingGapReason,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TerminalHandlingPricing {
    pub charges: Vec<TerminalHandlingCharge>,
    pub gaps: Vec<TerminalHandlingPricingGap>,
    /// Started, unfinished work covered by this carrier's explicit contract.
    pub pending: Vec<TerminalHandlingId>,
    /// Visible work at yards without a service contract; statistics only.
    pub uncontracted: Vec<TerminalHandlingId>,
    /// Visible work whose authored contract names another payer.
    pub excluded: Vec<TerminalHandlingId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalHandlingPricingError {
    InvalidContract {
        yard: YardId,
        reason: &'static str,
    },
    ConflictingContract(YardId),
    ConflictingContractIdentity {
        id: String,
        version: u32,
    },
    InvalidHandling {
        handling: TerminalHandlingId,
        reason: &'static str,
    },
    ConflictingHandling(TerminalHandlingId),
    ReusedHandlingEvent {
        first: Box<TerminalHandlingId>,
        second: Box<TerminalHandlingId>,
    },
    OverlappingHandling {
        first: Box<TerminalHandlingId>,
        second: Box<TerminalHandlingId>,
    },
}

impl std::fmt::Display for TerminalHandlingPricingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "synthetic terminal handling: {self:?}")
    }
}

impl std::error::Error for TerminalHandlingPricingError {}

fn named(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn normalize_contracts(
    contracts: &[TerminalHandlingContract],
) -> Result<BTreeMap<YardId, &TerminalHandlingContract>, TerminalHandlingPricingError> {
    let mut by_yard = BTreeMap::<YardId, &TerminalHandlingContract>::new();
    let mut by_identity = BTreeMap::<(&str, u32), &TerminalHandlingContract>::new();
    for contract in contracts {
        if !named(&contract.id) || !named(&contract.payee) || contract.version == 0 {
            return Err(TerminalHandlingPricingError::InvalidContract {
                yard: contract.yard,
                reason: "contract needs a nonempty identity and payee and positive version",
            });
        }
        let identity = (contract.id.as_str(), contract.version);
        if let Some(known) = by_identity.get(&identity)
            && *known != contract
        {
            return Err(TerminalHandlingPricingError::ConflictingContractIdentity {
                id: contract.id.clone(),
                version: contract.version,
            });
        }
        if let Some(known) = by_yard.get(&contract.yard)
            && *known != contract
        {
            return Err(TerminalHandlingPricingError::ConflictingContract(
                contract.yard,
            ));
        }
        by_identity.insert(identity, contract);
        by_yard.insert(contract.yard, contract);
    }
    Ok(by_yard)
}

fn normalize_actual(
    actual: &[ActualHandling],
) -> Result<BTreeMap<TerminalHandlingId, ActualHandling>, TerminalHandlingPricingError> {
    let mut unique = BTreeMap::<TerminalHandlingId, ActualHandling>::new();
    for &work in actual {
        let invalid = |reason| TerminalHandlingPricingError::InvalidHandling {
            handling: work.id(),
            reason,
        };
        if work.car.kind().code() != 3 || work.train.kind().code() != 2 {
            return Err(invalid("car or train has the wrong entity kind"));
        }
        if work.arrival.phase != Phase::Release
            || work.arrival.target != work.train
            || work.arrival.origin != work.train
        {
            return Err(invalid(
                "arrival must be this train's committed rear clearance",
            ));
        }
        let yard_event = |event: EventKey| {
            event.phase == Phase::Yard
                && event.target.kind().code() == 1
                && event.target.serial() == u64::from(work.yard.get())
                && event.origin == event.target
        };
        if !yard_event(work.started) || work.started <= work.arrival {
            return Err(invalid("start must be a yard event after actual arrival"));
        }
        match work.completed {
            Some(completed) => {
                let elapsed = i128::from(completed.t.get()) - i128::from(work.started.t.get());
                if !yard_event(completed)
                    || completed <= work.started
                    || work.work_ms == 0
                    || elapsed != i128::from(work.work_ms)
                {
                    return Err(invalid(
                        "completion must close exactly the positive actual work duration",
                    ));
                }
            }
            None if work.work_ms != 0 => {
                return Err(invalid(
                    "unfinished work must not carry a forecast quantity",
                ));
            }
            None => (),
        }
        if let Some(known) = unique.get(&work.id()) {
            if *known != work {
                return Err(TerminalHandlingPricingError::ConflictingHandling(work.id()));
            }
        } else {
            unique.insert(work.id(), work);
        }
    }

    let mut events = BTreeMap::new();
    for work in unique.values() {
        for event in std::iter::once(work.started).chain(work.completed) {
            if let Some(first) = events.insert((event.origin, event.oseq), work.id()) {
                return Err(TerminalHandlingPricingError::ReusedHandlingEvent {
                    first: Box::new(first),
                    second: Box::new(work.id()),
                });
            }
        }
    }
    let mut by_server: Vec<_> = unique.values().collect();
    by_server.sort_by_key(|work| (work.yard, work.server, work.started, work.id()));
    for pair in by_server.windows(2) {
        let (first, second) = (pair[0], pair[1]);
        if (first.yard, first.server) == (second.yard, second.server)
            && first.completed.is_none_or(|event| event > second.started)
        {
            return Err(TerminalHandlingPricingError::OverlappingHandling {
                first: Box::new(first.id()),
                second: Box::new(second.id()),
            });
        }
    }
    Ok(unique)
}

fn hourly_cents(ms: u64, rate: u64, rounding: PayRounding) -> Option<i64> {
    const HOUR: u128 = 3_600_000;
    let numerator = u128::from(ms).checked_mul(u128::from(rate))?;
    let whole = numerator / HOUR;
    let remainder = numerator % HOUR;
    let up = match rounding {
        PayRounding::Floor => false,
        PayRounding::Ceiling => remainder != 0,
        PayRounding::HalfEven => remainder * 2 > HOUR || (remainder * 2 == HOUR && whole % 2 == 1),
    };
    i64::try_from(whole.checked_add(u128::from(up))?).ok()
}

fn leg(work: &ActualHandling, kind: &str) -> String {
    let mut leg = format!(
        "terminal_handling:{}:{}:{}:",
        work.yard.get(),
        work.car.serial(),
        work.train.serial(),
    );
    for byte in work.arrival.to_bytes() {
        write!(leg, "{byte:02x}").expect("writing to a String cannot fail");
    }
    write!(leg, ":{kind}").expect("writing to a String cannot fail");
    leg
}

fn component(
    result: &mut TerminalHandlingPricing,
    work: &ActualHandling,
    contract: &TerminalHandlingContract,
    kind: &str,
    quantity_ms: u64,
    cents: Option<i64>,
    completed: EventKey,
) {
    match cents {
        Some(cents) if cents > 0 => result.charges.push(TerminalHandlingCharge {
            handling: work.id(),
            contract_id: contract.id.clone(),
            contract_version: contract.version,
            payer: contract.payer,
            payee: contract.payee.clone(),
            kind: kind.into(),
            quantity_ms,
            cents,
            earned_at: completed.t,
            earned_by: completed,
            leg: leg(work, kind),
            source: *work,
        }),
        Some(_) => (), // An explicitly free component opens no item.
        None => result.gaps.push(TerminalHandlingPricingGap {
            handling: work.id(),
            kind: kind.into(),
            reason: TerminalHandlingGapReason::Overflow,
        }),
    }
}

/// Price authenticated completed handling through an inclusive observation
/// tick under an explicitly authored supplier contract for `carrier`.
///
/// Exact duplicate observations and contracts are idempotent. Conflicting
/// identities, invalid events and overlapping server work reject the complete
/// call. Arithmetic overflow is a scoped gap; other components remain usable.
/// Output is canonical by yard, arrival, car, train, then job/work component.
/// Future starts produce no output, and an unobserved completion produces only
/// a pending identity. No monetary amount or future completion is forecast.
pub fn price_terminal_handling(
    actual: &[ActualHandling],
    contracts: &[TerminalHandlingContract],
    carrier: RailroadId,
    until: Tick,
) -> Result<TerminalHandlingPricing, TerminalHandlingPricingError> {
    let contracts = normalize_contracts(contracts)?;
    let actual = normalize_actual(actual)?;
    let mut result = TerminalHandlingPricing::default();
    for work in actual.values() {
        if work.started.t > until {
            continue;
        }
        let Some(contract) = contracts.get(&work.yard) else {
            result.uncontracted.push(work.id());
            continue;
        };
        if contract.payer != carrier {
            result.excluded.push(work.id());
            continue;
        }
        let Some(completed) = work.completed.filter(|event| event.t <= until) else {
            result.pending.push(work.id());
            continue;
        };
        component(
            &mut result,
            work,
            contract,
            "job",
            0,
            i64::try_from(contract.per_job_cents).ok(),
            completed,
        );
        component(
            &mut result,
            work,
            contract,
            "work",
            work.work_ms,
            hourly_cents(work.work_ms, contract.cents_per_hour, contract.rounding),
            completed,
        );
    }
    Ok(result)
}
